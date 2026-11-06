use std::{
	ffi::OsString,
	io::{self, BufRead, BufReader, ErrorKind},
	process::{Command, ExitStatus, Stdio},
};

use crate::capture::{OutputBuffer, Stream};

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

	let output = Command::new(program)
		.args(args)
		.stdout(Stdio::piped())
		.output()?;

	let mut buffer = OutputBuffer::default();
	for (stream, bytes) in [
		(Stream::Stdout, output.stdout.as_slice()),
		(Stream::Stderr, output.stderr.as_slice()),
	] {
		for line in BufReader::new(bytes).lines() {
			let text = line?;
			buffer.push(stream, text.as_bytes());
		}
	}

	Ok(Runner {
		command: command.to_vec(),
		stdout: output.stdout,
		stderr: output.stderr,
		status: output.status,
		output: buffer,
	})
}
