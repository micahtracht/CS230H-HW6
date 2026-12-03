use std::env;
use std::io::{self, BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};

const ADDRESS: &str = "127.0.0.1:8080";
const JOBS: [(&str, u16); 3] = [
    ("backup", 0x1234),
    ("send_email", 0x9876),
    ("generate_report", 0x6767),
];

struct Job {
    name: String,
    id: u16,
}

fn submit(queue: &mut Vec<Job>, request: &str) -> String {
    let mut fields = request.split_whitespace();
    let (Some("SUBMIT"), Some(name), Some(id), None) =
        (fields.next(), fields.next(), fields.next(), fields.next())
    else {
        return String::from("ERR expected SUBMIT <name> <hex-id>");
    };
    let Ok(id) = u16::from_str_radix(id.strip_prefix("0x").unwrap_or(id), 16) else {
        return String::from("ERR invalid hexadecimal job ID");
    };

    let job = Job {
        name: name.to_owned(),
        id,
    };
    let reply = format!("OK {} id=0x{:04X} position={}", job.name, job.id, queue.len() + 1);
    queue.push(job);
    reply
}

fn handle_client(mut stream: TcpStream, queue: &mut Vec<Job>) -> io::Result<()> {
    let mut request = String::new();
    BufReader::new(&stream).read_line(&mut request)?;
    writeln!(stream, "{}", submit(queue, &request))
}

fn run_server() -> io::Result<()> {
    let listener = TcpListener::bind(ADDRESS)?;
    println!("Job server listening on {}", listener.local_addr()?);
    let mut queue = Vec::new();
    for connection in listener.incoming() {
        if let Err(error) = handle_client(connection?, &mut queue) {
            eprintln!("Client connection failed: {error}");
        }
    }
    Ok(())
}

fn send_request(address: &str, request: &str) -> io::Result<String> {
    let mut stream = TcpStream::connect(address)?;
    writeln!(stream, "{request}")?;
    let mut reply = String::new();
    if BufReader::new(stream).read_line(&mut reply)? == 0 {
        return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "missing server reply"));
    }
    Ok(reply.trim_end().to_owned())
}

fn main() -> io::Result<()> {
    match env::args().nth(1).as_deref() {
        Some("server") => run_server(),
        Some("client") => {
            for (name, id) in JOBS {
                println!("{}", send_request(ADDRESS, &format!("SUBMIT {name} 0x{id:04X}"))?);
            }
            Ok(())
        }
        _ => Err(io::Error::new(io::ErrorKind::InvalidInput, "use cargo run -- server or cargo run -- client")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn queue_persists_across_connections() -> io::Result<()> {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let address = listener.local_addr()?.to_string();
        let server = thread::spawn(move || -> io::Result<Vec<Job>> {
            let mut queue = Vec::new();
            for connection in listener.incoming().take(3) {
                handle_client(connection?, &mut queue)?;
            }
            Ok(queue)
        });
        assert_eq!(send_request(&address, "SUBMIT backup 0x1234")?, "OK backup id=0x1234 position=1");
        assert_eq!(send_request(&address, "SUBMIT broken xyz")?, "ERR invalid hexadecimal job ID");
        assert_eq!(send_request(&address, "SUBMIT send_email 0x9876")?, "OK send_email id=0x9876 position=2");
        let queue = server.join().unwrap()?;
        assert_eq!(queue.len(), 2);
        assert_eq!(queue[0].name, "backup");
        assert_eq!(queue[1].id, 0x9876);
        Ok(())
    }
}
