use std::{
    hash::{DefaultHasher, Hash, Hasher},
    io::{self, ErrorKind},
    os::{linux::net::SocketAddrExt, unix::net::SocketAddr},
    path::Path,
};
use tokio::net::{unix::SocketAddr as TokioAddress, UnixListener, UnixStream};

pub struct Endpoint {
    address: TokioAddress,
    uid: u32,
}

fn authorized(stream: &UnixStream, uid: u32) -> io::Result<()> {
    if stream.peer_cred()?.uid() != uid {
        return Err(io::Error::new(
            ErrorKind::PermissionDenied,
            "Core peer has a different user ID",
        ));
    }
    Ok(())
}

impl Endpoint {
    pub fn new(dir: &Path) -> io::Result<Self> {
        // SAFETY: this reads the current effective UID and takes no pointers.
        let uid = unsafe { libc::geteuid() };
        let mut profile = DefaultHasher::new();
        dir.hash(&mut profile);
        // The name is a profile discriminator. Peer credentials, not the name, authorize access.
        let name = format!(
            "io.github.foidslayer1337.aegis.core-v1.{uid}.{:016x}",
            profile.finish()
        );
        Ok(Self {
            address: SocketAddr::from_abstract_name(name)?.into(),
            uid,
        })
    }

    pub async fn connect(&self) -> io::Result<UnixStream> {
        let stream = UnixStream::connect_addr(&self.address).await?;
        authorized(&stream, self.uid)?;
        Ok(stream)
    }

    pub fn bind(&self) -> io::Result<Server> {
        let listener = UnixListener::bind_addr(&self.address)?;
        Ok(Server {
            listener,
            uid: self.uid,
        })
    }
}

pub struct Server {
    listener: UnixListener,
    uid: u32,
}

impl Server {
    pub async fn accept(&mut self) -> io::Result<UnixStream> {
        let (stream, _) = self.listener.accept().await?;
        authorized(&stream, self.uid)?;
        Ok(stream)
    }

    pub fn finish(&mut self) {}
}
