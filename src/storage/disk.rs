use crate::storage::page::{Page, PAGE_SIZE};
use crate::Result;
use crate::SqlError;
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;

pub struct DiskManager {
    file: File,
    next_page_id: u64,
}

impl DiskManager {
    pub fn new(db_path: &str) -> Result<Self> {
        let path = Path::new(db_path);
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .open(path)
            .map_err(|e| SqlError::StorageError(format!("Cannot open db file: {}", e)))?;

        let file_size = file.metadata().map(|m| m.len()).unwrap_or(0);
        let next_page_id = file_size / PAGE_SIZE as u64;

        Ok(DiskManager { file, next_page_id })
    }

    pub fn read_page(&mut self, page_id: u64) -> Result<Page> {
        let mut page = Page::new(page_id);
        let offset = page_id as u64 * PAGE_SIZE as u64;

        self.file
            .seek(SeekFrom::Start(offset))
            .map_err(|e| SqlError::StorageError(format!("Seek error: {}", e)))?;

        let bytes_read = self
            .file
            .read(&mut page.data)
            .map_err(|e| SqlError::StorageError(format!("Read error: {}", e)))?;

        if bytes_read == 0 {
            // Return empty page for new pages
            page.data = [0u8; PAGE_SIZE];
        }

        Ok(page)
    }

    pub fn write_page(&mut self, page_id: u64, data: &[u8; PAGE_SIZE]) -> Result<()> {
        let offset = page_id as u64 * PAGE_SIZE as u64;

        self.file
            .seek(SeekFrom::Start(offset))
            .map_err(|e| SqlError::StorageError(format!("Seek error: {}", e)))?;

        self.file
            .write_all(data)
            .map_err(|e| SqlError::StorageError(format!("Write error: {}", e)))?;

        self.file
            .flush()
            .map_err(|e| SqlError::StorageError(format!("Flush error: {}", e)))?;

        if page_id >= self.next_page_id {
            self.next_page_id = page_id + 1;
        }

        Ok(())
    }

    pub fn allocate_page(&mut self) -> u64 {
        let id = self.next_page_id;
        self.next_page_id += 1;
        id
    }

    pub fn num_pages(&self) -> u64 {
        self.next_page_id
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_disk_manager() {
        let path = "test_disk.db";
        let _ = fs::remove_file(path);

        let mut dm = DiskManager::new(path).unwrap();
        let page_id = dm.allocate_page();
        assert_eq!(page_id, 0);

        let mut data = [0u8; PAGE_SIZE];
        data[0] = 42;
        dm.write_page(page_id, &data).unwrap();

        let page = dm.read_page(page_id).unwrap();
        assert_eq!(page.data[0], 42);

        let _ = fs::remove_file(path);
    }
}
