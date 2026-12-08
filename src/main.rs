use std::io::Error;

use socketcan::{CanSocket, Socket};

fn main() -> Result<(), Error> {
    let socket = CanSocket::open("vcan0")?;
    println!("Listening to vcan...");

    loop {
        let frame = socket.read_frame()?;
        println!("frame received! {:?}", frame);
    }
}
