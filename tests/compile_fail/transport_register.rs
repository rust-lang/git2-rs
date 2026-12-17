use git2::transport::{self, Service, SmartSubtransport, SmartSubtransportStream, Transport};
use git2::{Direction, Error, Remote, Repository};

struct DummySubtransport;

impl SmartSubtransport for DummySubtransport {
    fn action(
        &self,
        _url: &str,
        _service: Service,
    ) -> Result<Box<dyn SmartSubtransportStream>, Error> {
        Err(Error::from_str("dummy"))
    }

    fn close(&self) -> Result<(), Error> {
        Ok(())
    }
}

fn main() -> Result<(), Error> {
    unsafe {
        transport::register("mirror", |_remote| {
            let mirror = Remote::create_detached("mirror://example.org")?;
            // C holds transport->owner as a reference to the remote, but the remote is deallocated after this callback returns
            Transport::smart(&mirror, true, DummySubtransport)
        })?;
    }

    let dir = tempfile::tempdir().unwrap();
    let repo = Repository::init(dir.path())?;
    let mut origin = repo.remote("origin", "mirror://github.com/rust-lang/git2-rs")?;
    let res = origin.connect(Direction::Fetch);
    println!("connect: {:?}", res.err().map(|e| e.message().to_owned()));
    Ok(())
}
