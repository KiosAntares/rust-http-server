use std::{
    net::{TcpListener, TcpStream},
    io::{BufReader, prelude::*},
    fs,
};


fn main() {
    println!("Starting network socket");
    
    let listener = TcpListener::bind("192.168.80.153:8080").unwrap();

    let file_list = fs::read_dir(".").unwrap();

    let files = file_list.map(|file| file.unwrap().file_name());
    let files_str = files.map(|fname| fname.to_string_lossy().into()).collect();

    for file in files_str {
        println!("file {}", file);
    }

    for stream in listener.incoming() {
        let stream = stream.unwrap();
        println!("Connection established");
        handle(stream, files_str);
    }
}

fn response(status: &str, content: String) -> String{
    let http_status = format!("HTTP/1.1 {status}");
    let len = content.len();

    let response = format!("{http_status}\r\nContent-Length: {len}\r\n\r\n{content}");
    return response;
}

fn handle(mut stream: TcpStream, files: Vec<String>) {
    let buffer = BufReader::new(&stream);
    // let http_rq: Vec<_> = buffer
    //     .lines()
    //     .map(|result| result.unwrap())
    //     .take_while(|line| !line.is_empty())
    //     .collect();

    let http_rq_line = buffer.lines().next().unwrap().unwrap();
    let mut split = http_rq_line.split_whitespace();
    let path = split.nth(1).unwrap();
    println!("Request path: {path}");
   
    let (status, content) = match &path[..] {
        "/" => ("200 OK", fs::read_to_string("hello.html").unwrap()),
        "/test" => ("200 OK", fs::read_to_string("test.html").unwrap()),
        _ => ("404 NOT FOUND", String::new()),
    };

    let response = response(status, content);
    stream.write_all(response.as_bytes()).unwrap();
}
