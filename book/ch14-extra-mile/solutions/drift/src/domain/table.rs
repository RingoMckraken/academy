//! Dense storage for things with ids: Chapter 13's data-oriented layout.

/// Rows kept sorted by key in contiguous `Vec`s.
///
/// The `BTreeMap` this replaces is a tree of heap nodes: iterating it
/// follows pointers from node to node, and the CPU can't predict where
/// the next one is. Here, iteration walks one array front to back, which
/// is the access pattern caches and prefetchers are built for.
///
/// Lookup is a binary search over `keys`, a separate column of small
/// `Copy` ids. Searching touches only that column, so many more keys fit
/// in each cache line than if every comparison had to load a whole row.
///
/// Inserting a new key in the middle shifts everything after it: O(n).
/// That's fine for Drift, where ships and systems are added rarely and
/// mostly in increasing id order (which appends), but read every tick.
///
/// Every row also has a **row index**, its position in the table. Other
/// columns can be stored in parallel `Vec`s indexed the same way (an
/// entity-component layout): see `World`'s price history.
#[derive(Debug, Clone)]
pub struct Table<K, T> {
    keys: Vec<K>,
    rows: Vec<T>,
}

// Written out because `#[derive(Default)]` would require `K: Default` and
// `T: Default`, which an empty table doesn't need.
impl<K, T> Default for Table<K, T> {
    fn default() -> Table<K, T> {
        Table {
            keys: Vec::new(),
            rows: Vec::new(),
        }
    }
}

/// Where `Table::insert` put a row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Inserted {
    /// A new key, now at this row index. Rows after it moved up by one.
    New(usize),
    /// The key existed; its row, at this index, was replaced.
    Replaced(usize),
}

impl<K: Ord + Copy, T> Table<K, T> {
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// The row index of `key`, if present.
    pub fn row_of(&self, key: K) -> Option<usize> {
        self.keys.binary_search(&key).ok()
    }

    pub fn get(&self, key: K) -> Option<&T> {
        self.row_of(key).map(|i| &self.rows[i])
    }

    pub fn get_mut(&mut self, key: K) -> Option<&mut T> {
        self.row_of(key).map(|i| &mut self.rows[i])
    }

    pub fn contains(&self, key: K) -> bool {
        self.row_of(key).is_some()
    }

    /// Add a row, or replace the row with the same key.
    pub fn insert(&mut self, key: K, row: T) -> Inserted {
        // The common case, keys arriving in increasing order, appends
        // without searching.
        if self.keys.last().is_none_or(|last| *last < key) {
            self.keys.push(key);
            self.rows.push(row);
            return Inserted::New(self.rows.len() - 1);
        }
        match self.keys.binary_search(&key) {
            Ok(i) => {
                self.rows[i] = row;
                Inserted::Replaced(i)
            }
            Err(i) => {
                self.keys.insert(i, key);
                self.rows.insert(i, row);
                Inserted::New(i)
            }
        }
    }

    /// Every row, in key order.
    pub fn rows(&self) -> &[T] {
        &self.rows
    }

    pub fn rows_mut(&mut self) -> &mut [T] {
        &mut self.rows
    }

    /// Every key, in order.
    pub fn keys(&self) -> &[K] {
        &self.keys
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_rows_sorted_whatever_the_insertion_order() {
        let mut table = Table::default();
        for key in [40, 2, 9, 1000, 3] {
            table.insert(key, key * 10);
        }
        assert_eq!(table.keys(), [2, 3, 9, 40, 1000]);
        assert_eq!(table.rows(), [20, 30, 90, 400, 10_000]);
        assert_eq!(table.get(9), Some(&90));
        assert_eq!(table.get(10), None);
    }

    #[test]
    fn insert_reports_where_the_row_went() {
        let mut table = Table::default();
        assert_eq!(table.insert(5, 'a'), Inserted::New(0));
        assert_eq!(table.insert(9, 'b'), Inserted::New(1));
        assert_eq!(table.insert(7, 'c'), Inserted::New(1));
        assert_eq!(table.insert(9, 'd'), Inserted::Replaced(2));
        assert_eq!(table.rows(), ['a', 'c', 'd']);
    }

    #[test]
    fn any_u32_is_a_key() {
        let mut table = Table::default();
        table.insert(u32::MAX, "max");
        table.insert(0, "zero");
        assert_eq!(table.get(u32::MAX), Some(&"max"));
        assert_eq!(table.len(), 2);
    }
}
