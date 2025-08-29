use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;

pub fn smoke() {
    let listener = TcpListener::bind("0.0.0.0:8080").expect("Failed to bind");
    println!("Listening on port 8080");

    for stream in listener.incoming() {
        if let Ok(stream) = stream {
            thread::spawn(move || {
                let mut stream = stream;
                let mut buffer = Vec::with_capacity(1024 * 1024);
                buffer.resize(buffer.capacity(), 0);

                loop {
                    match stream.read(&mut buffer) {
                        Ok(0) => {
                            break;
                        }
                        Ok(bytes_read) => {
                            if stream.write_all(&buffer[..bytes_read]).is_err() {
                                break;
                            }
                        }
                        Err(_) => break,
                    }
                }
            });
        }
    }
}
