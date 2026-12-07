//! A crate for using libcurl as a backend for HTTP git requests with git2-rs.
//!
//! To configure libgit2's HTTP transport,
//! use [`register`] with an [`Easy`] handle
//! or [`register2`] with an [`Easy2`] handle.
//!
//! It is not recommended to use this crate wherever possible. The current
//! libcurl backend used, `curl-rust`, only supports executing a request in one
//! method call implying no streaming support. This consequently means that
//! when a repository is cloned the entire contents of the repo are downloaded
//! into memory, and *then* written off to disk by libgit2 afterwards. It
//! should be possible to alleviate this problem in the future.
//!
//! > **NOTE**: At this time this crate likely does not support a `git push`
//! >           operation, only clones.
//!
//! # HTTP transport registration
//!
//! The first handle registered through [`register`] or [`register2`] lives for the rest of the process.
//! The transport reuses its proxy, TLS, and timeout settings.
//! For each request it sets the URL, HTTP method, and user agent,
//! replaces the request headers, and enables redirects.
//! It sets the POST body when Git supplies data.
//!
//! ```no_run
//! use curl::easy::Easy2;
//! use git2_curl::{register2, GitHttpHandler};
//!
//! let mut handle = Easy2::new(GitHttpHandler::default());
//! handle.proxy("http://proxy.example.org:8080")?;
//! // At process startup, before creating any Git transports.
//! unsafe { register2(handle) };
//! # Ok::<(), curl::Error>(())
//! ```

#![doc(html_root_url = "https://docs.rs/git2-curl/0.23.0-rc.1")]
#![deny(missing_docs)]
#![warn(rust_2018_idioms)]
#![cfg_attr(test, deny(warnings))]

use std::cell::RefCell;
use std::error;
use std::fmt;
use std::io::prelude::*;
use std::io::{self, Cursor};
use std::str;
use std::sync::{Arc, Mutex, Once};

use curl::easy::{Easy, Easy2, Handler, InfoType, List, WriteError};
use git2::transport::SmartSubtransportStream;
use git2::transport::{Service, SmartSubtransport, Transport};
use git2::Error;
use log::{debug, info};
use url::Url;

#[derive(Default)]
struct Response {
    content_type: Option<String>,
    body: Vec<u8>,
}

impl Handler for Response {
    fn header(&mut self, header: &[u8]) -> bool {
        if let Ok(header) = str::from_utf8(header) {
            if let Some((name, value)) = header.split_once(": ") {
                if name.eq_ignore_ascii_case("Content-Type") {
                    self.content_type = Some(value.trim().to_string());
                }
            }
        }
        true
    }

    fn write(&mut self, buf: &[u8]) -> Result<usize, WriteError> {
        self.body.extend_from_slice(buf);
        Ok(buf.len())
    }
}

fn perform_easy(handle: &mut Easy) -> Result<Response, curl::Error> {
    let response = RefCell::new(Response::default());
    {
        let mut transfer = handle.transfer();
        transfer.header_function(|header| response.borrow_mut().header(header))?;
        transfer.write_function(|buf| response.borrow_mut().write(buf))?;
        transfer.perform()?;
    }
    Ok(response.into_inner())
}

type DebugCallback = dyn FnMut(InfoType, &[u8]) + Send;

/// Curl callbacks used by the Git HTTP transport.
///
/// Create the handle with `Easy2::new(GitHttpHandler::default())`,
/// configure its curl options, then pass it to [`register2`].
#[derive(Default)]
pub struct GitHttpHandler {
    response: Response,
    debug: Option<Box<DebugCallback>>,
}

impl GitHttpHandler {
    /// Set the callback for verbose curl output.
    ///
    /// Enable [`Easy2::verbose`] on the handle to receive these messages.
    /// By default, curl-rust writes verbose output to stderr.
    pub fn debug_function<F>(&mut self, callback: F)
    where
        F: FnMut(InfoType, &[u8]) + Send + 'static,
    {
        self.debug = Some(Box::new(callback));
    }
}

impl Handler for GitHttpHandler {
    fn header(&mut self, header: &[u8]) -> bool {
        self.response.header(header)
    }

    fn write(&mut self, buf: &[u8]) -> Result<usize, WriteError> {
        self.response.write(buf)
    }

    fn debug(&mut self, kind: InfoType, bytes: &[u8]) {
        match &mut self.debug {
            Some(callback) => callback(kind, bytes),
            None => self.response.debug(kind, bytes),
        }
    }
}

impl fmt::Debug for GitHttpHandler {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GitHttpHandler").finish_non_exhaustive()
    }
}

enum Handle {
    Easy(Easy),
    Easy2(Easy2<GitHttpHandler>),
}

// curl-rust exposes the same option setters on both handles without a shared trait.
macro_rules! with_handle {
    ($handle:expr, |$h:ident| $body:expr) => {
        match $handle {
            Handle::Easy($h) => $body,
            Handle::Easy2($h) => $body,
        }
    };
}

impl Handle {
    fn perform(&mut self) -> Result<Response, curl::Error> {
        match self {
            Self::Easy(handle) => perform_easy(handle),
            Self::Easy2(handle) => {
                let result = handle.perform();
                // Release partial pack data even when the transfer failed.
                let response = std::mem::take(&mut handle.get_mut().response);
                result?;
                Ok(response)
            }
        }
    }
}

struct CurlTransport {
    handle: Arc<Mutex<Handle>>,
    /// The URL of the remote server, e.g. `https://github.com/user/repo`
    ///
    /// This is an empty string until the first action is performed.
    /// If there is an HTTP redirect, this will be updated with the new URL.
    base_url: Arc<Mutex<String>>,
}

struct CurlSubtransport {
    handle: Arc<Mutex<Handle>>,
    service: &'static str,
    url_path: &'static str,
    base_url: Arc<Mutex<String>>,
    method: &'static str,
    reader: Option<Cursor<Vec<u8>>>,
    sent_request: bool,
}

/// Register an [`Easy`] handle for HTTP requests made by libgit2.
/// See [HTTP transport registration](crate#http-transport-registration) for handle configuration.
///
/// This function may be called concurrently with itself or [`register2`].
/// Only the first handle registered through either function is used.
/// All others are discarded.
///
/// # Safety
///
/// Synchronize registration with calls that create libgit2 transports
/// or register transports directly through [`git2::transport::register`].
pub unsafe fn register(handle: Easy) {
    unsafe { register_handle(Handle::Easy(handle)) };
}

/// Like [`register`], but accepts an `Easy2<GitHttpHandler>` handle.
/// See [HTTP transport registration](crate#http-transport-registration) for handle configuration.
///
/// This function may be called concurrently with itself or [`register`].
/// Only the first handle registered through either function is used.
/// All others are discarded.
///
/// # Safety
///
/// Synchronize registration with calls that create libgit2 transports
/// or register transports directly through [`git2::transport::register`].
pub unsafe fn register2(mut handle: Easy2<GitHttpHandler>) {
    handle.get_mut().response = Response::default();
    unsafe { register_handle(Handle::Easy2(handle)) };
}

unsafe fn register_handle(handle: Handle) {
    static INIT: Once = Once::new();

    let handle = Arc::new(Mutex::new(handle));
    let handle2 = handle.clone();
    INIT.call_once(move || {
        git2::transport::register("http", move |remote| factory(remote, handle.clone())).unwrap();
        git2::transport::register("https", move |remote| factory(remote, handle2.clone())).unwrap();
    });
}

fn factory(remote: &git2::Remote<'_>, handle: Arc<Mutex<Handle>>) -> Result<Transport, Error> {
    Transport::smart(
        remote,
        true,
        CurlTransport {
            handle: handle,
            base_url: Arc::new(Mutex::new(String::new())),
        },
    )
}

impl SmartSubtransport for CurlTransport {
    fn action(
        &self,
        url: &str,
        action: Service,
    ) -> Result<Box<dyn SmartSubtransportStream>, Error> {
        let mut base_url = self.base_url.lock().unwrap();
        if base_url.len() == 0 {
            *base_url = url.to_string();
        }
        let (service, path, method) = match action {
            Service::UploadPackLs => ("upload-pack", "/info/refs?service=git-upload-pack", "GET"),
            Service::UploadPack => ("upload-pack", "/git-upload-pack", "POST"),
            Service::ReceivePackLs => {
                ("receive-pack", "/info/refs?service=git-receive-pack", "GET")
            }
            Service::ReceivePack => ("receive-pack", "/git-receive-pack", "POST"),
        };
        info!("action {} {}", service, path);
        Ok(Box::new(CurlSubtransport {
            handle: self.handle.clone(),
            service: service,
            url_path: path,
            base_url: self.base_url.clone(),
            method: method,
            reader: None,
            sent_request: false,
        }))
    }

    fn close(&self) -> Result<(), Error> {
        Ok(()) // ...
    }
}

impl CurlSubtransport {
    fn err<E: Into<Box<dyn error::Error + Send + Sync>>>(&self, err: E) -> io::Error {
        io::Error::new(io::ErrorKind::Other, err)
    }

    fn execute(&mut self, data: &[u8]) -> io::Result<()> {
        if self.sent_request {
            return Err(self.err("already sent HTTP request"));
        }
        let agent = format!("git/1.0 (git2-curl {})", env!("CARGO_PKG_VERSION"));

        // Parse our input URL to figure out the host
        let url = format!("{}{}", self.base_url.lock().unwrap(), self.url_path);
        let parsed = Url::parse(&url).map_err(|_| self.err("invalid url, failed to parse"))?;
        let host = match parsed.host_str() {
            Some(host) => host,
            None => return Err(self.err("invalid url, did not have a host")),
        };

        // Prep the request
        debug!("request to {}", url);
        let mut h = self.handle.lock().unwrap();
        with_handle!(&mut *h, |h| {
            h.url(&url)?;
            h.useragent(&agent)?;
            h.follow_location(true)?;
            match self.method {
                "GET" => h.get(true)?,
                "PUT" => h.put(true)?,
                "POST" => h.post(true)?,
                other => h.custom_request(other)?,
            }

            let mut headers = List::new();
            headers.append(&format!("Host: {}", host))?;
            if data.len() > 0 {
                h.post_fields_copy(data)?;
                headers.append(&format!(
                    "Accept: application/x-git-{}-result",
                    self.service
                ))?;
                headers.append(&format!(
                    "Content-Type: \
                     application/x-git-{}-request",
                    self.service
                ))?;
            } else {
                headers.append("Accept: */*")?;
            }
            headers.append("Expect:")?;
            h.http_headers(headers)
        })?;

        let response = h.perform()?;
        let code = with_handle!(&mut *h, |h| h.response_code())?;
        if code != 200 {
            return Err(self.err(
                &format!(
                    "failed to receive HTTP 200 response: \
                     got {}",
                    code
                )[..],
            ));
        }

        // Check returned headers
        let expected = match self.method {
            "GET" => format!("application/x-git-{}-advertisement", self.service),
            _ => format!("application/x-git-{}-result", self.service),
        };
        match response.content_type {
            Some(ref content_type) if *content_type != expected => {
                return Err(self.err(
                    &format!(
                        "expected a Content-Type header \
                         with `{}` but found `{}`",
                        expected, content_type
                    )[..],
                ))
            }
            Some(..) => {}
            None => {
                return Err(self.err(
                    &format!(
                        "expected a Content-Type header \
                         with `{}` but didn't find one",
                        expected
                    )[..],
                ))
            }
        }

        // Ok, time to read off some data.
        let rdr = Cursor::new(response.body);
        self.reader = Some(rdr);

        // If there was a redirect, update the `CurlTransport` with the new base.
        if let Ok(Some(effective_url)) = with_handle!(&mut *h, |h| h.effective_url()) {
            let new_base = if effective_url.ends_with(self.url_path) {
                // Strip the action from the end.
                &effective_url[..effective_url.len() - self.url_path.len()]
            } else {
                // I'm not sure if this code path makes sense, but it's what
                // libgit does.
                effective_url
            };
            *self.base_url.lock().unwrap() = new_base.to_string();
        }

        Ok(())
    }
}

impl Read for CurlSubtransport {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.reader.is_none() {
            self.execute(&[])?;
        }
        self.reader.as_mut().unwrap().read(buf)
    }
}

impl Write for CurlSubtransport {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        if self.reader.is_none() {
            self.execute(data)?;
        }
        Ok(data.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
