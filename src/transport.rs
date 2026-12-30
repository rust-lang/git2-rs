//! Interfaces for adding custom transports to libgit2

use libc::{c_char, c_int, c_uint, c_void, size_t};
use std::ffi::{CStr, CString};
use std::io;
use std::io::prelude::*;
use std::marker::PhantomData;
use std::mem;
use std::ptr;
use std::slice;
use std::str;

use crate::panic;
use crate::raw;
use crate::util::Binding;
use crate::Cred;
use crate::CredentialType;
use crate::Error;
use crate::Remote;

/// A transport is a structure which knows how to transfer data to and from a
/// remote.
///
/// This transport is a representation of the raw transport underneath it, which
/// is similar to a trait object in Rust.
#[allow(missing_copy_implementations)]
pub struct Transport<'remote> {
    raw: *mut raw::git_transport,
    owned: bool,
    remote: PhantomData<&'remote ()>,
}

/// Interface used by smart transports.
///
/// The full-fledged definition of transports has to deal with lots of
/// nitty-gritty details of the git protocol, but "smart transports" largely
/// only need to deal with read() and write() of data over a channel.
///
/// A smart subtransport is contained within an instance of a smart transport
/// and is delegated to in order to actually conduct network activity to push or
/// pull data from a remote.
pub trait SmartSubtransport<S = Box<dyn SmartSubtransportStream>>: Send + 'static {
    /// Indicates that this subtransport will be performing the specified action
    /// on the specified URL.
    ///
    /// This function is responsible for making any network connections and
    /// returns a stream which can be read and written from in order to
    /// negotiate the git protocol.
    fn action(&self, url: &str, action: Service) -> Result<S, Error>;

    /// Terminates a connection with the remote.
    ///
    /// Each subtransport is guaranteed a call to close() between calls to
    /// action(), except for the following two natural progressions of actions
    /// against a constant URL.
    ///
    /// 1. UploadPackLs -> UploadPack
    /// 2. ReceivePackLs -> ReceivePack
    fn close(&self) -> Result<(), Error>;
}

/// Actions that a smart transport can ask a subtransport to perform
#[derive(Copy, Clone, PartialEq, Debug)]
#[allow(missing_docs)]
pub enum Service {
    UploadPackLs,
    UploadPack,
    ReceivePackLs,
    ReceivePack,
}

/// An instance of a stream over which a smart transport will communicate with a
/// remote.
///
/// Currently this only requires the standard `Read` and `Write` traits. This
/// trait also does not need to be implemented manually as long as the `Read`
/// and `Write` traits are implemented.
pub trait SmartSubtransportStream: Read + Write + Send + 'static {}

impl<T: Read + Write + Send + 'static> SmartSubtransportStream for T {}

/// Access to the remote callbacks for the current smart transport operation.
pub struct TransportContext<'a> {
    // Borrow the active stream's owner pointer.
    owner: &'a mut *mut raw::git_transport,
}

impl TransportContext<'_> {
    /// Ask the remote's credential callback for credentials for `url`.
    ///
    /// Returns `None` if the callback is absent or declines the request.
    pub fn credentials(
        &mut self,
        url: &str,
        username_from_url: Option<&str>,
        allowed_types: CredentialType,
    ) -> Result<Option<Cred>, Error> {
        let url = CString::new(url)?;
        let username = crate::opt_cstr(username_from_url)?;

        let (acquire, payload) = unsafe {
            let mut options = mem::MaybeUninit::uninit();
            try_call!(raw::git_transport_remote_connect_options(
                options.as_mut_ptr(),
                *self.owner
            ));
            let mut options = options.assume_init();
            // The copy owns its headers and proxy URL.
            // The callback payload belongs to the current remote operation.
            let callback = (options.callbacks.credentials, options.callbacks.payload);
            raw::git_remote_connect_options_dispose(&mut options);
            callback
        };

        let Some(acquire) = acquire else {
            return Ok(None);
        };

        let mut credential = ptr::null_mut();

        match acquire(
            &mut credential,
            url.as_ptr(),
            username.as_ref().map_or(ptr::null(), |s| s.as_ptr()),
            allowed_types.bits(),
            payload,
        ) {
            0 if credential.is_null() => Err(Error::from_str(
                "credential callback succeeded without returning a credential",
            )),
            0 => Ok(Some(unsafe { Binding::from_raw(credential) })),
            raw::GIT_PASSTHROUGH => Ok(None),
            code if code > 0 => Ok(None),
            code => {
                panic::check();
                Err(Error::last_error(code))
            }
        }
    }
}

/// A smart transport stream that can use the remote's callbacks during I/O.
///
/// Pass a subtransport returning this stream to [`Transport::smart_rpc_with_context`].
pub trait SmartSubtransportStreamWithContext: Send + 'static {
    /// Read bytes from the remote into `buf`.
    fn read_with_context(
        &mut self,
        buf: &mut [u8],
        context: &mut TransportContext<'_>,
    ) -> io::Result<usize>;

    /// Write the entire buffer to the remote.
    fn write_all_with_context(
        &mut self,
        buf: &[u8],
        context: &mut TransportContext<'_>,
    ) -> io::Result<()>;
}

impl SmartSubtransportStreamWithContext for Box<dyn SmartSubtransportStream> {
    fn read_with_context(
        &mut self,
        buf: &mut [u8],
        _: &mut TransportContext<'_>,
    ) -> io::Result<usize> {
        Read::read(self, buf).map_err(legacy_stream_error)
    }

    fn write_all_with_context(
        &mut self,
        buf: &[u8],
        _: &mut TransportContext<'_>,
    ) -> io::Result<()> {
        Write::write_all(self, buf).map_err(legacy_stream_error)
    }
}

// To keep the API backward compatible without breaking change.
fn legacy_stream_error(error: io::Error) -> io::Error {
    io::Error::other(error.to_string())
}

type TransportFactory = dyn for<'remote> Fn(&'remote Remote<'_>) -> Result<Transport<'remote>, Error>
    + Send
    + Sync
    + 'static;

/// Boxed data payload used for registering new transports.
///
/// Currently only contains a field which knows how to create transports.
struct TransportData {
    factory: Box<TransportFactory>,
}

/// Instance of a `git_smart_subtransport`, must use `#[repr(C)]` to ensure that
/// the C fields come first.
#[repr(C)]
struct RawSmartSubtransport<S> {
    raw: raw::git_smart_subtransport,
    stream: Option<*mut raw::git_smart_subtransport_stream>,
    rpc: bool,
    owner: *mut raw::git_transport,
    obj: S,
}

/// Instance of a `git_smart_subtransport_stream`, must use `#[repr(C)]` to
/// ensure that the C fields come first.
#[repr(C)]
struct RawSmartSubtransportStream<S> {
    raw: raw::git_smart_subtransport_stream,
    owner: *mut raw::git_transport,
    obj: S,
}

/// Add a custom transport definition, to be used in addition to the built-in
/// set of transports that come with libgit2.
///
/// # Safety
///
/// This function is unsafe as it needs to be externally synchronized with calls
/// to creation of other transports.
pub unsafe fn register<F>(prefix: &str, factory: F) -> Result<(), Error>
where
    F: for<'remote> Fn(&'remote Remote<'_>) -> Result<Transport<'remote>, Error>
        + Send
        + Sync
        + 'static,
{
    crate::init();
    let mut data = Box::new(TransportData {
        factory: Box::new(factory),
    });
    let prefix = CString::new(prefix)?;
    let datap = (&mut *data) as *mut TransportData as *mut c_void;
    let factory: raw::git_transport_cb = Some(transport_factory);
    try_call!(raw::git_transport_register(prefix, factory, datap));
    mem::forget(data);
    Ok(())
}

impl<'remote> Transport<'remote> {
    /// Creates a new transport which will use the "smart" transport protocol
    /// for transferring data.
    ///
    /// A smart transport requires a *subtransport* over which data is actually
    /// communicated, but this subtransport largely just needs to be able to
    /// read() and write(). The subtransport provided will be used to make
    /// connections which can then be read/written from.
    ///
    /// The `rpc` argument is `true` if the protocol is stateless, false
    /// otherwise. For example `http://` is stateless but `git://` is not.
    pub fn smart<S>(
        remote: &'remote Remote<'_>,
        rpc: bool,
        subtransport: S,
    ) -> Result<Transport<'remote>, Error>
    where
        S: SmartSubtransport,
    {
        Self::smart_inner(remote, rpc, subtransport)
    }

    /// Create a stateless smart transport
    /// whose streams can invoke remote callbacks during I/O.
    pub fn smart_rpc_with_context<S, T>(
        remote: &'remote Remote<'_>,
        subtransport: S,
    ) -> Result<Transport<'remote>, Error>
    where
        S: SmartSubtransport<T>,
        T: SmartSubtransportStreamWithContext,
    {
        Self::smart_inner(remote, true, subtransport)
    }

    fn smart_inner<S, T>(
        remote: &'remote Remote<'_>,
        rpc: bool,
        subtransport: S,
    ) -> Result<Transport<'remote>, Error>
    where
        S: SmartSubtransport<T>,
        T: SmartSubtransportStreamWithContext,
    {
        let mut ret = ptr::null_mut();

        let mut raw = Box::new(RawSmartSubtransport {
            raw: raw::git_smart_subtransport {
                action: Some(subtransport_action::<S, T>),
                close: Some(subtransport_close::<S, T>),
                free: Some(subtransport_free::<S>),
            },
            stream: None,
            rpc,
            owner: ptr::null_mut(),
            obj: subtransport,
        });
        let mut defn = raw::git_smart_subtransport_definition {
            callback: Some(smart_factory::<S>),
            rpc: rpc as c_uint,
            param: &mut *raw as *mut _ as *mut _,
        };

        // Currently there's no way to pass a payload via the
        // git_smart_subtransport_definition structure, but it's only used as a
        // configuration for the initial creation of the smart transport (verified
        // by reading the current code, hopefully it doesn't change!).
        //
        // We, however, need some state (gotta pass in our
        // `RawSmartSubtransport`). This also means that this block must be
        // entirely synchronized with a lock (boo!)
        unsafe {
            try_call!(raw::git_transport_smart(
                &mut ret,
                remote.raw(),
                &mut defn as *mut _ as *mut _
            ));
        }
        mem::forget(raw); // ownership transport to `ret`
        return Ok(Transport {
            raw: ret,
            owned: true,
            remote: PhantomData,
        });

        extern "C" fn smart_factory<S>(
            out: *mut *mut raw::git_smart_subtransport,
            owner: *mut raw::git_transport,
            ptr: *mut c_void,
        ) -> c_int {
            unsafe {
                let subtransport = ptr as *mut RawSmartSubtransport<S>;
                (*subtransport).owner = owner;
                *out = subtransport as *mut raw::git_smart_subtransport;
            }
            0
        }
    }
}

impl Drop for Transport<'_> {
    #[expect(clippy::unwrap_used, reason = "Not yet fixed")]
    fn drop(&mut self) {
        if self.owned {
            unsafe { (*self.raw).free.unwrap()(self.raw) }
        }
    }
}

// callback used by register() to create new transports
extern "C" fn transport_factory(
    out: *mut *mut raw::git_transport,
    owner: *mut raw::git_remote,
    param: *mut c_void,
) -> c_int {
    struct Bomb<'a> {
        remote: Option<Remote<'a>>,
    }
    impl<'a> Drop for Bomb<'a> {
        fn drop(&mut self) {
            // TODO: maybe a method instead?
            mem::forget(self.remote.take());
        }
    }

    #[expect(clippy::unwrap_used, reason = "Not yet fixed")]
    panic::wrap(|| {
        let remote = Bomb {
            remote: Some(unsafe { Binding::from_raw(owner) }),
        };
        let data = unsafe { &mut *(param as *mut TransportData) };
        let rc = match (data.factory)(remote.remote.as_ref().unwrap()) {
            Ok(mut transport) => {
                unsafe {
                    *out = transport.raw;
                }
                transport.owned = false;
                0
            }
            Err(e) => (unsafe { e.raw_set_git_error() }) as c_int,
        };
        rc
    })
    .unwrap_or(-1)
}

// callback used by smart transports to delegate an action to a
// `SmartSubtransport` trait object.
#[expect(clippy::unwrap_used, reason = "Not yet fixed")]
extern "C" fn subtransport_action<
    S: SmartSubtransport<T>,
    T: SmartSubtransportStreamWithContext,
>(
    stream: *mut *mut raw::git_smart_subtransport_stream,
    raw_transport: *mut raw::git_smart_subtransport,
    url: *const c_char,
    action: raw::git_smart_service_t,
) -> c_int {
    panic::wrap(|| {
        let url = unsafe { CStr::from_ptr(url) }.to_bytes();
        let url = match str::from_utf8(url).ok() {
            Some(s) => s,
            None => return -1,
        };
        let action = match action {
            raw::GIT_SERVICE_UPLOADPACK_LS => Service::UploadPackLs,
            raw::GIT_SERVICE_UPLOADPACK => Service::UploadPack,
            raw::GIT_SERVICE_RECEIVEPACK_LS => Service::ReceivePackLs,
            raw::GIT_SERVICE_RECEIVEPACK => Service::ReceivePack,
            n => panic!("unknown action: {}", n),
        };

        let transport = unsafe { &mut *(raw_transport as *mut RawSmartSubtransport<S>) };
        // Note: we only need to generate if rpc is on. Else, for receive-pack and upload-pack
        // libgit2 reuses the stream generated for receive-pack-ls or upload-pack-ls.
        let generate_stream =
            transport.rpc || action == Service::UploadPackLs || action == Service::ReceivePackLs;
        if generate_stream {
            let obj = match transport.obj.action(url, action) {
                Ok(s) => s,
                Err(e) => return unsafe { e.raw_set_git_error() },
            };
            unsafe {
                *stream = mem::transmute::<
                    Box<RawSmartSubtransportStream<T>>,
                    *mut raw::git_smart_subtransport_stream,
                >(Box::new(RawSmartSubtransportStream {
                    raw: raw::git_smart_subtransport_stream {
                        subtransport: raw_transport,
                        read: Some(stream_read::<T>),
                        write: Some(stream_write::<T>),
                        free: Some(stream_free::<T>),
                    },
                    owner: transport.owner,
                    obj,
                }));
            }
            transport.stream = Some(unsafe { *stream });
        } else {
            if transport.stream.is_none() {
                return -1;
            }
            unsafe {
                *stream = transport.stream.unwrap();
            }
        }
        0
    })
    .unwrap_or(-1)
}

// callback used by smart transports to close a `SmartSubtransport` trait
// object.
extern "C" fn subtransport_close<S: SmartSubtransport<T>, T>(
    transport: *mut raw::git_smart_subtransport,
) -> c_int {
    let ret = panic::wrap(|| {
        let transport = unsafe { &mut *(transport as *mut RawSmartSubtransport<S>) };
        transport.obj.close()
    });
    match ret {
        Some(Ok(())) => 0,
        Some(Err(e)) => (unsafe { e.raw_set_git_error() }) as c_int,
        None => -1,
    }
}

// callback used by smart transports to free a `SmartSubtransport` trait
// object.
extern "C" fn subtransport_free<S>(transport: *mut raw::git_smart_subtransport) {
    let _ = panic::wrap(|| unsafe {
        mem::transmute::<*mut raw::git_smart_subtransport, Box<RawSmartSubtransport<S>>>(transport);
    });
}

// callback used by smart transports to read from a `SmartSubtransportStream`
// object.
extern "C" fn stream_read<S: SmartSubtransportStreamWithContext>(
    stream: *mut raw::git_smart_subtransport_stream,
    buffer: *mut c_char,
    buf_size: size_t,
    bytes_read: *mut size_t,
) -> c_int {
    let ret = panic::wrap(|| {
        let transport = unsafe { &mut *(stream as *mut RawSmartSubtransportStream<S>) };
        let buf = unsafe { slice::from_raw_parts_mut(buffer as *mut u8, buf_size as usize) };
        let mut context = TransportContext {
            owner: &mut transport.owner,
        };
        match transport.obj.read_with_context(buf, &mut context) {
            Ok(n) => {
                unsafe {
                    *bytes_read = n as size_t;
                }
                Ok(n)
            }
            e => e,
        }
    });
    match ret {
        Some(Ok(_)) => 0,
        Some(Err(e)) => unsafe { set_err_io(&e) },
        None => -1,
    }
}

// callback used by smart transports to write to a `SmartSubtransportStream`
// object.
extern "C" fn stream_write<S: SmartSubtransportStreamWithContext>(
    stream: *mut raw::git_smart_subtransport_stream,
    buffer: *const c_char,
    len: size_t,
) -> c_int {
    let ret = panic::wrap(|| {
        let transport = unsafe { &mut *(stream as *mut RawSmartSubtransportStream<S>) };
        let buf = unsafe { slice::from_raw_parts(buffer as *const u8, len as usize) };
        let mut context = TransportContext {
            owner: &mut transport.owner,
        };
        transport.obj.write_all_with_context(buf, &mut context)
    });
    match ret {
        Some(Ok(())) => 0,
        Some(Err(e)) => unsafe { set_err_io(&e) },
        None => -1,
    }
}

#[expect(clippy::unwrap_used, reason = "Not yet fixed")]
unsafe fn set_err_io(e: &io::Error) -> c_int {
    let (code, class, message) = match e.get_ref().and_then(|cause| cause.downcast_ref::<Error>()) {
        Some(error) if (error.raw_code() as c_int) < 0 => (
            error.raw_code() as c_int,
            error.raw_class(),
            CString::new(error.message()),
        ),
        _ => (-2, raw::GIT_ERROR_NET, CString::new(e.to_string())),
    };
    let message = message.unwrap();
    raw::git_error_set_str(class as c_int, message.as_ptr());
    code
}

// callback used by smart transports to free a `SmartSubtransportStream`
// object.
extern "C" fn stream_free<S>(stream: *mut raw::git_smart_subtransport_stream) {
    let _ = panic::wrap(|| unsafe {
        mem::transmute::<*mut raw::git_smart_subtransport_stream, Box<RawSmartSubtransportStream<S>>>(
            stream,
        );
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ErrorClass, ErrorCode};
    use std::sync::Once;

    struct DummyTransport;

    // in lieu of lazy_static
    fn dummy_error() -> Error {
        Error::new(ErrorCode::Ambiguous, ErrorClass::Net, "bleh")
    }

    impl SmartSubtransport for DummyTransport {
        fn action(
            &self,
            _url: &str,
            _service: Service,
        ) -> Result<Box<dyn SmartSubtransportStream>, Error> {
            Err(dummy_error())
        }

        fn close(&self) -> Result<(), Error> {
            Ok(())
        }
    }

    #[test]
    fn transport_error_propagates() {
        static INIT: Once = Once::new();

        unsafe {
            INIT.call_once(|| {
                register("dummy", move |remote| {
                    Transport::smart(remote, true, DummyTransport)
                })
                .unwrap();
            })
        }

        let (_td, repo) = crate::test::repo_init();
        t!(repo.remote("origin", "dummy://ball"));

        let mut origin = t!(repo.find_remote("origin"));

        match origin.fetch(&["main"], None, None) {
            Ok(()) => unreachable!(),
            Err(e) => assert_eq!(e, dummy_error()),
        }
    }

    #[test]
    fn context_stream_requests_credentials() {
        const URL: &str = "contextstream://host/repo";

        struct TestStream;

        impl SmartSubtransportStreamWithContext for TestStream {
            fn read_with_context(
                &mut self,
                _: &mut [u8],
                context: &mut TransportContext<'_>,
            ) -> io::Result<usize> {
                let allowed = CredentialType::USER_PASS_PLAINTEXT;
                let cred = context
                    .credentials(URL, Some("user"), allowed)
                    .map_err(io::Error::other)?
                    .unwrap();
                assert_eq!(cred.userpass(), Some((&b"user"[..], &b"pass"[..])));
                Ok(0)
            }

            fn write_all_with_context(
                &mut self,
                _: &[u8],
                _: &mut TransportContext<'_>,
            ) -> io::Result<()> {
                unreachable!()
            }
        }
        impl SmartSubtransport<TestStream> for TestStream {
            fn action(&self, _: &str, _: Service) -> Result<TestStream, Error> {
                Ok(TestStream)
            }
            fn close(&self) -> Result<(), Error> {
                Ok(())
            }
        }

        fn connect(
            remote: &mut Remote<'_>,
            credential: fn() -> Result<Cred, Error>,
        ) -> Result<(), Error> {
            let mut callbacks = crate::RemoteCallbacks::new();
            callbacks.credentials(|url, username, allowed| {
                assert_eq!(url, URL);
                assert_eq!(username, Some("user"));
                assert_eq!(allowed, CredentialType::USER_PASS_PLAINTEXT);
                credential()
            });
            remote
                .connect_auth(crate::Direction::Fetch, Some(callbacks), None)
                .map(drop)
        }

        fn refused() -> Error {
            Error::new(ErrorCode::User, ErrorClass::Callback, "credentials refused")
        }

        unsafe {
            t!(register("contextstream", |remote| {
                Transport::smart_rpc_with_context(remote, TestStream)
            }));
        }
        let (_td, repo) = crate::test::repo_init();
        let mut remote = t!(repo.remote_anonymous(URL));

        // The stream reports the end of the stream once it has checked the credential.
        let error = connect(&mut remote, || Cred::userpass_plaintext("user", "pass")).unwrap_err();
        assert_eq!(error.code(), ErrorCode::Eof);

        // The callback's error keeps its code and class.
        let error = connect(&mut remote, || Err(refused())).unwrap_err();
        assert_eq!(error, refused());
    }

    #[test]
    fn factory_error_propagates() {
        static INIT: Once = Once::new();

        fn factory_error() -> Error {
            Error::new(ErrorCode::Auth, ErrorClass::Net, "factory refused")
        }

        unsafe {
            INIT.call_once(|| {
                register("failfactory", move |_remote| Err(factory_error())).unwrap();
            })
        }

        let (_td, repo) = crate::test::repo_init();
        let mut remote = t!(repo.remote_anonymous("failfactory://x"));

        let err = remote
            .connect(crate::Direction::Fetch)
            .expect_err("Connection should fail");
        assert_eq!(err, factory_error());
    }
}
