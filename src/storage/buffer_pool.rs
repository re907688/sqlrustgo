use crate::storage::page::{Page, PAGE_SIZE};
use std::collections::HashMap;

pub struct BufferPool {
    pages: HashMap<u64, Page>,
    capacity: usize,
    access_order: Vec<u64>,
}

impl BufferPool {
    pub fn new(capacity: usize) -> Self {
        BufferPool {
            pages: HashMap::new(),
            capacity,
            access_order: Vec::new(),
        }
    }

    pub fn get_page(&mut self, page_id: u64) -> Option<&mut Page> {
        if self.pages.contains_key(&page_id) {
            // Move to front (LRU)
            self.access_order.retain(|&id| id != page_id);
            self.access_order.push(page_id);
        }
        self.pages.get_mut(&page_id)
    }

    pub fn insert_page(&mut self, page: Page) -> Result<(), &'static str> {
        if self.pages.len() >= self.capacity && !self.pages.contains_key(&page.page_id) {
            self.evict_page()?;
        }
        let id = page.page_id;
        self.pages.insert(id, page);
        self.access_order.retain(|&pid| pid != id);
        self.access_order.push(id);
        Ok(())
    }

    pub fn remove_page(&mut self, page_id: u64) -> Option<Page> {
        self.access_order.retain(|&id| id != page_id);
        self.pages.remove(&page_id)
    }

    pub fn flush_all(&self) -> Vec<(u64, [u8; PAGE_SIZE])> {
        let mut dirty_pages = Vec::new();
        for (id, page) in &self.pages {
            if page.is_dirty {
                dirty_pages.push((*id, page.data));
            }
        }
        dirty_pages
    }

    fn evict_page(&mut self) -> Result<(), &'static str> {
        if let Some(&id) = self.access_order.first() {
            if let Some(page) = self.pages.get(&id) {
                if page.pin_count > 0 {
                    return Err("All pages are pinned");
                }
            }
            self.pages.remove(&id);
            self.access_order.remove(0);
            Ok(())
        } else {
            Err("Buffer pool is empty")
        }
    }

    pub fn size(&self) -> usize {
        self.pages.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_buffer_pool_basic() {
        let mut pool = BufferPool::new(2);
        let page1 = Page::new(1);
        let page2 = Page::new(2);

        pool.insert_page(page1).unwrap();
        pool.insert_page(page2).unwrap();
        assert_eq!(pool.size(), 2);

        let p = pool.get_page(1).unwrap();
        assert_eq!(p.page_id, 1);
    }

    #[test]
    fn test_buffer_pool_eviction() {
        let mut pool = BufferPool::new(2);
        pool.insert_page(Page::new(1)).unwrap();
        pool.insert_page(Page::new(2)).unwrap();
        pool.insert_page(Page::new(3)).unwrap(); // Should evict page 1

        assert!(pool.get_page(1).is_none());
        assert!(pool.get_page(2).is_some());
        assert!(pool.get_page(3).is_some());
    }
}
