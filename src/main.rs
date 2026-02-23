use std::env;
use std::io::{self, Write};

fn main() {
    // 1. Parse command-line arguments.
    // If no arguments are provided, default to "y".
    // Otherwise, join all arguments with a space.
    let args: Vec<String> = env::args().skip(1).collect();
    let text = if args.is_empty() {
        "y".to_string()
    } else {
        args.join(" ")
    };

    // 2. Append a newline to the text and convert to bytes.
    let line = format!("{}\n", text);
    let line_bytes = line.as_bytes();

    // 3. Create a reasonably sized buffer (e.g., 64 KB).
    // This dramatically reduces the number of `write` system calls.
    let buffer_size = 64 * 1024;
    let mut buffer = Vec::with_capacity(buffer_size);

    // Fill the buffer with as many complete lines as will fit.
    while buffer.len() + line_bytes.len() <= buffer.capacity() {
        buffer.extend_from_slice(line_bytes);
    }

    // 4. Lock standard output for performance.
    // Locking avoids the overhead of acquiring/releasing a lock on every write.
    let stdout = io::stdout();
    let mut handle = stdout.lock();

    // 5. Write the buffer in an infinite loop.
    // We break the loop silently if an error occurs (e.g., when piped to `head` 
    // and the pipe is closed, which throws a BrokenPipe error).
    loop {
        if handle.write_all(&buffer).is_err() {
            break;
        }
    }
}