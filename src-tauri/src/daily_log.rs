use std::{
    fs::{self, File, OpenOptions},
    io::{self, Write},
    path::PathBuf,
};

use chrono::{Local, NaiveDate};

use crate::log_policy::{self, MAX_LOG_FILE_SIZE};

pub(crate) struct DailyLogWriter {
    dir: PathBuf,
    date: Option<NaiveDate>,
    file: Option<File>,
    buffer: Vec<u8>,
}

impl DailyLogWriter {
    pub(crate) fn new(dir: PathBuf) -> io::Result<Self> {
        fs::create_dir_all(&dir)?;
        Ok(Self {
            dir,
            date: None,
            file: None,
            buffer: Vec::new(),
        })
    }

    fn open_date(&mut self, date: NaiveDate) -> io::Result<()> {
        if self.date != Some(date) {
            self.file = Some(
                OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(self.dir.join(log_policy::log_file_name(date)))?,
            );
            self.date = Some(date);
        }
        Ok(())
    }

    fn flush_on_date(&mut self, date: NaiveDate) -> io::Result<()> {
        if self.buffer.is_empty() {
            return Ok(());
        }

        self.open_date(date)?;
        let Some(file) = self.file.as_mut() else {
            return Err(io::Error::other("daily log file is not open"));
        };
        if file
            .metadata()?
            .len()
            .saturating_add(self.buffer.len() as u64)
            > MAX_LOG_FILE_SIZE
        {
            file.set_len(0)?;
        }
        file.write_all(&self.buffer)?;
        file.flush()?;
        self.buffer.clear();
        Ok(())
    }
}

impl Write for DailyLogWriter {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.buffer.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.flush_on_date(Local::now().date_naive())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_each_day_to_a_separate_file() {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or_default();
        let dir = std::env::temp_dir().join(format!("lanzou-next-log-test-{unique}"));
        let first_date = NaiveDate::from_ymd_opt(2026, 12, 1).expect("valid date");
        let second_date = NaiveDate::from_ymd_opt(2026, 12, 2).expect("valid date");
        let mut writer = DailyLogWriter::new(dir.clone()).expect("create log writer");

        writer.write_all(b"first day\n").expect("buffer first log");
        writer.flush_on_date(first_date).expect("write first day");
        writer.write_all(b"second day\n").expect("buffer second log");
        writer.flush_on_date(second_date).expect("write second day");
        drop(writer);

        assert_eq!(
            fs::read_to_string(dir.join(log_policy::log_file_name(first_date)))
                .expect("read first day"),
            "first day\n"
        );
        assert_eq!(
            fs::read_to_string(dir.join(log_policy::log_file_name(second_date)))
                .expect("read second day"),
            "second day\n"
        );
        fs::remove_dir_all(dir).expect("remove test logs");
    }
}