# CS230H Homework 6: TCP Job Queue

The three jobs from HW5 now reach the scheduler over a local TCP connection.
The server and client are both in `src/main.rs` and use Rust's standard library.

## Run

In one terminal, start the server with `cargo run -- server`. In a second
terminal in the same directory, run `cargo run -- client`. A fresh server replies:

```text
OK backup id=0x1234 position=1
OK send_email id=0x9876 position=2
OK generate_report id=0x6767 position=3
```

Run the client again to see positions 4 through 6. The server keeps its queue
in memory until you stop it with Ctrl+C.

## From request to queue

The client opens a connection to `127.0.0.1:8080` with `TcpStream::connect`
and sends one line, such as `SUBMIT backup 0x1234`. The newline tells the server
where the request ends even if TCP delivers it in pieces.

The server accepts the connection, reads the line with `BufReader::read_line`,
and parses the job name and hexadecimal ID. It appends valid jobs to its
`Vec<Job>` and sends their one-based queue position back with `writeln!`,
which uses the `Write` trait on the stream. An invalid request receives an
`ERR` reply and leaves the queue unchanged. The server handles one connection
at a time, so it owns the queue directly.

## Checks

`cargo test` starts a server on an available loopback port. The test sends
two valid jobs with an invalid request between them, checks the replies,
and inspects the queue after the connections close.
