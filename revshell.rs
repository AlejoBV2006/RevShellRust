#![windows_subsystem = "windows"]
use std::io::{self, Read, Write};
use std::net::TcpListener;
use std::thread;

fn main() -> io::Result<()>{
    let listener = TcpListener::bind("0.0.0.0:3991")?; 
    println!("En escucha en 3991");
    
    if let Ok((mut stream, _addr)) = listener.accept() {
        let mut stream_clone = stream.try_clone()?; 

        thread::spawn(move || {
            let mut buffer = [0; 1024]; 
            while let Ok(n) = stream_clone.read(&mut buffer) {
                if n == 0 { break; }
                print!("{}", String::from_utf8_lossy(&buffer[..n]));
                io::stdout().flush().unwrap();
            }
        });

        let mut input = String::new();

        loop {
            input.clear();
            io::stdin().read_line(&mut input)?;
            stream.write_all(input.as_bytes())?;
        }
    }
    Ok(())
}