//! A server on this computer that plays somebody else's.

use axum::Router;
use std::net::SocketAddr;
use std::sync::Mutex;
use std::time::Duration;
use tokio::runtime::Runtime;

/// A server that can go away with every connection it has, and come back at the
/// same address: that is what a lost network looks like to a program.
pub struct Server {
    pub address: SocketAddr,
    routes: Router,
    runtime: Mutex<Option<Runtime>>,
}

impl Server {
    pub fn open(routes: Router) -> Self {
        let server = Self {
            address: std::net::TcpListener::bind("127.0.0.1:0")
                .and_then(|probe| probe.local_addr())
                .unwrap(),
            routes,
            runtime: Mutex::default(),
        };
        server.come_back();
        server
    }

    pub fn url(&self) -> String {
        format!("http://{}", self.address)
    }

    pub fn go_away(&self) {
        if let Some(runtime) = self.runtime.lock().unwrap().take() {
            runtime.shutdown_background();
            // That doesn't wait. Somebody who got through to the server while it
            // closed doesn't send again: what they sent may have arrived.
            while std::net::TcpStream::connect(self.address).is_ok() {
                std::thread::sleep(Duration::from_millis(10));
            }
        }
    }

    pub fn come_back(&self) {
        let runtime = Runtime::new().unwrap();
        let (routes, address) = (self.routes.clone(), self.address);
        let (up, is_up) = std::sync::mpsc::channel();
        runtime.spawn(async move {
            // A Mac keeps the address for a moment after the last one left it.
            let mut tries = 0;
            let listener = loop {
                match tokio::net::TcpListener::bind(address).await {
                    Ok(listener) => break listener,
                    Err(e) if tries == 40 => panic!("{address}: {e}"),
                    Err(_) => tries += 1,
                }
                tokio::time::sleep(Duration::from_millis(100)).await;
            };
            up.send(()).unwrap();
            axum::serve(listener, routes).await.unwrap();
        });
        is_up.recv_timeout(Duration::from_secs(5)).unwrap();
        *self.runtime.lock().unwrap() = Some(runtime);
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.go_away();
    }
}
