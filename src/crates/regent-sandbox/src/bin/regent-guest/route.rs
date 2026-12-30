//! Limit buffering per connection. A stalled consumer loses only its own
//! stream. Do not block PID 1's command or cancellation handling.
use std::io;
use std::net::{Shutdown, TcpStream};
use std::sync::mpsc;

const QUEUE_SIZE: usize = 8;

pub struct Route {
    socket: TcpStream,
    sender: mpsc::SyncSender<Vec<u8>>,
}

impl Route {
    pub fn new(socket: &TcpStream) -> io::Result<(Self, mpsc::Receiver<Vec<u8>>)> {
        let (sender, receiver) = mpsc::sync_channel(QUEUE_SIZE);
        Ok((
            Self {
                socket: socket.try_clone()?,
                sender,
            },
            receiver,
        ))
    }

    pub fn receive(&self, bytes: Vec<u8>) {
        if self.sender.try_send(bytes).is_err() {
            let _ = self.socket.shutdown(Shutdown::Both);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;
    use std::net::TcpListener;
    use std::time::Duration;

    #[test]
    fn a_slow_connection_does_not_terminate_other_calls() {
        let socket = TcpListener::bind("127.0.0.1:0").unwrap();
        let mut slow = TcpStream::connect(socket.local_addr().unwrap()).unwrap();
        slow.set_read_timeout(Some(Duration::from_secs(1))).unwrap();
        let (first, _pending) = Route::new(&socket.accept().unwrap().0).unwrap();
        let other = TcpStream::connect(socket.local_addr().unwrap()).unwrap();
        let (second, live) = Route::new(&socket.accept().unwrap().0).unwrap();
        for _ in 0..=QUEUE_SIZE {
            first.receive(vec![1]);
        }
        assert_eq!(slow.read(&mut [0]).unwrap(), 0);
        second.receive(vec![2, 3]);
        assert_eq!(
            live.recv_timeout(Duration::from_secs(1)).unwrap(),
            vec![2, 3]
        );
        drop(other);
    }
}
