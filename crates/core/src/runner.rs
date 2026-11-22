use std::{
    ffi::OsString,
    io::{self, ErrorKind, Read, Write},
    process::{Command, ExitStatus, Stdio},
    sync::{Arc, Mutex, mpsc},
    thread,
    time::Duration,
};

use crate::capture::{OutputBuffer, Stream};

const READ_BUFFER_SIZE: usize = 8 * 1024;

#[derive(Debug)]
pub struct Runner {
    pub command: Vec<OsString>,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    pub status: ExitStatus,
    pub output: OutputBuffer,
}

pub fn run(command: &[OsString]) -> io::Result<Runner> {
    let Some((program, args)) = command.split_first() else {
        return Err(io::Error::new(
            ErrorKind::InvalidInput,
            "command cannot be empty",
        ));
    };

    let mut child = Command::new(program)
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let stdout = child.stdout.take().expect("stdout was piped");
    let stderr = child.stderr.take().expect("stderr was piped");
    let output = Arc::new(Mutex::new(OutputBuffer::default()));
    let (broken_pipe_tx, broken_pipe_rx) = mpsc::channel();

    let stdout_output = Arc::clone(&output);
    let stdout_broken_pipe = broken_pipe_tx.clone();
    let stdout_thread = thread::spawn(move || {
        let stdout_handle = io::stdout();
        drain(
            stdout,
            stdout_handle.lock(),
            Stream::Stdout,
            stdout_output,
            stdout_broken_pipe,
        )
    });

    let stderr_output = Arc::clone(&output);
    let stderr_broken_pipe = broken_pipe_tx.clone();
    let stderr_thread = thread::spawn(move || {
        let stderr_handle = io::stderr();
        drain(
            stderr,
            stderr_handle.lock(),
            Stream::Stderr,
            stderr_output,
            stderr_broken_pipe,
        )
    });

    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }

        if broken_pipe_rx.try_recv().is_ok()
            && let Err(error) = child.kill()
            && child.try_wait()?.is_none()
        {
            return Err(error);
        }

        thread::sleep(Duration::from_millis(10));
    };
    let stdout = join_drain(stdout_thread);
    let stderr = join_drain(stderr_thread);
    let stdout = stdout?;
    let stderr = stderr?;
    let output = Arc::try_unwrap(output)
        .map_err(|_| io::Error::other("output capture still has active readers"))?
        .into_inner()
        .map_err(|_| io::Error::other("output capture lock was poisoned"))?;

    Ok(Runner {
        command: command.to_vec(),
        stdout,
        stderr,
        status,
        output,
    })
}

fn join_drain(thread: thread::JoinHandle<io::Result<Vec<u8>>>) -> io::Result<Vec<u8>> {
    thread
        .join()
        .map_err(|_| io::Error::other("output drain thread panicked"))?
}

fn drain<R: Read, W: Write>(
    mut reader: R,
    mut writer: W,
    stream: Stream,
    output: Arc<Mutex<OutputBuffer>>,
    broken_pipe: mpsc::Sender<()>,
) -> io::Result<Vec<u8>> {
    let max_bytes = OutputBuffer::DEFAULT_MAX_BYTES;
    let mut read_buffer = [0; READ_BUFFER_SIZE];
    let mut tail = Vec::with_capacity(max_bytes);
    let mut line = Vec::with_capacity(max_bytes);
    let mut forwarding_error = None;

    loop {
        let bytes_read = reader.read(&mut read_buffer)?;
        if bytes_read == 0 {
            break;
        }

        let bytes = &read_buffer[..bytes_read];
        append_tail(&mut tail, bytes, max_bytes);
        let mut stop_reading = false;
        if forwarding_error.is_none()
            && let Err(error) = writer.write_all(bytes).and_then(|()| writer.flush())
        {
            if error.kind() == ErrorKind::BrokenPipe {
                let _ = broken_pipe.send(());
                stop_reading = true;
            } else {
                forwarding_error = Some(error);
            }
        }

        for segment in bytes.split_inclusive(|byte| *byte == b'\n') {
            let terminated = segment.last() == Some(&b'\n');
            let content = if terminated {
                &segment[..segment.len() - 1]
            } else {
                segment
            };
            append_tail(&mut line, content, max_bytes);
            if terminated {
                output
                    .lock()
                    .map_err(|_| io::Error::other("output capture lock was poisoned"))?
                    .push(stream, &line);
                line.clear();
            }
        }
        if stop_reading {
            break;
        }
    }

    if !line.is_empty() {
        output
            .lock()
            .map_err(|_| io::Error::other("output capture lock was poisoned"))?
            .push(stream, &line);
    }

    if let Some(error) = forwarding_error {
        return Err(error);
    }

    Ok(tail)
}

fn append_tail(buffer: &mut Vec<u8>, bytes: &[u8], max_bytes: usize) {
    if bytes.len() >= max_bytes {
        buffer.clear();
        buffer.extend_from_slice(&bytes[bytes.len() - max_bytes..]);
        return;
    }

    let overflow = buffer
        .len()
        .saturating_add(bytes.len())
        .saturating_sub(max_bytes);
    if overflow > 0 {
        buffer.drain(..overflow);
    }
    buffer.extend_from_slice(bytes);
}

#[cfg(test)]
mod tests {
    use std::{
        io::{self, Cursor, ErrorKind, Write},
        sync::{Arc, Mutex, mpsc},
    };

    use super::{READ_BUFFER_SIZE, drain};
    use crate::capture::{OutputBuffer, Stream};

    #[test]
    fn drain_forwards_all_bytes_and_bounds_unterminated_output() {
        let max_bytes = OutputBuffer::DEFAULT_MAX_BYTES;
        let input = vec![b'x'; max_bytes * 2];
        let output = Arc::new(Mutex::new(OutputBuffer::default()));
        let mut forwarded = Vec::new();
        let (broken_pipe, _) = mpsc::channel();

        let tail = drain(
            Cursor::new(&input),
            &mut forwarded,
            Stream::Stdout,
            Arc::clone(&output),
            broken_pipe,
        )
        .unwrap();

        assert_eq!(forwarded, input);
        assert_eq!(tail, vec![b'x'; max_bytes]);
        let output = output.lock().unwrap();
        assert_eq!(output.total_bytes(), max_bytes);
        assert_eq!(output.lines().next().unwrap().text.len(), max_bytes);
    }

    #[test]
    fn drain_captures_lines_in_order_and_forwards_original_bytes() {
        let input = b"first\n\xffsecond\n";
        let output = Arc::new(Mutex::new(OutputBuffer::default()));
        let mut forwarded = Vec::new();
        let (broken_pipe, _) = mpsc::channel();

        drain(
            Cursor::new(input),
            &mut forwarded,
            Stream::Stderr,
            Arc::clone(&output),
            broken_pipe,
        )
        .unwrap();

        assert_eq!(forwarded, input);
        let output = output.lock().unwrap();
        let lines: Vec<_> = output.lines().map(|line| line.text.as_str()).collect();
        assert_eq!(lines, ["first", "�second"]);
        assert!(output.lines().all(|line| line.stream == Stream::Stderr));
    }

    struct BrokenPipeWriter;

    impl Write for BrokenPipeWriter {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(io::Error::new(ErrorKind::BrokenPipe, "consumer closed"))
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn drain_stops_reading_when_forwarding_hits_broken_pipe() {
        let input = vec![b'x'; OutputBuffer::DEFAULT_MAX_BYTES * 2];
        let output = Arc::new(Mutex::new(OutputBuffer::default()));
        let (broken_pipe, broken_pipe_rx) = mpsc::channel();

        let tail = drain(
            Cursor::new(&input),
            BrokenPipeWriter,
            Stream::Stdout,
            output,
            broken_pipe,
        )
        .unwrap();

        assert_eq!(tail.len(), READ_BUFFER_SIZE);
        assert!(broken_pipe_rx.try_recv().is_ok());
    }
}
