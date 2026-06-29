pub const PAGE_SIZE: usize = 4096;

#[derive(Debug, Clone, PartialEq)]
pub struct Page {
    pub data: [u8; PAGE_SIZE],
    pub page_id: u64,
    pub is_dirty: bool,
    pub pin_count: u32,
}

impl Page {
    pub fn new(page_id: u64) -> Self {
        Page {
            data: [0u8; PAGE_SIZE],
            page_id,
            is_dirty: false,
            pin_count: 0,
        }
    }

    pub fn read_data(&self, offset: usize, len: usize) -> Option<&[u8]> {
        if offset + len <= PAGE_SIZE {
            Some(&self.data[offset..offset + len])
        } else {
            None
        }
    }

    pub fn write_data(&mut self, offset: usize, data: &[u8]) -> Result<(), &'static str> {
        if offset + data.len() <= PAGE_SIZE {
            self.data[offset..offset + data.len()].copy_from_slice(data);
            self.is_dirty = true;
            Ok(())
        } else {
            Err("Data exceeds page size")
        }
    }

    pub fn mark_dirty(&mut self) {
        self.is_dirty = true;
    }

    pub fn pin(&mut self) {
        self.pin_count += 1;
    }

    pub fn unpin(&mut self) {
        if self.pin_count > 0 {
            self.pin_count -= 1;
        }
    }
}
