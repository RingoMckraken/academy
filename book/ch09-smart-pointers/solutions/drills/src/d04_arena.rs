#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Handle {
    index: usize,
    generation: u32,
}

#[derive(Debug)]
enum Slot<T> {
    Occupied {
        generation: u32,
        value: T,
    },
    Free {
        generation: u32,
        next_free: Option<usize>,
    },
}

#[derive(Debug)]
pub struct Arena<T> {
    slots: Vec<Slot<T>>,
    first_free: Option<usize>,
    len: usize,
}

impl<T> Default for Arena<T> {
    fn default() -> Self {
        Arena {
            slots: Vec::new(),
            first_free: None,
            len: 0,
        }
    }
}

impl<T> Arena<T> {
    pub fn new() -> Arena<T> {
        Arena::default()
    }

    pub fn insert(&mut self, value: T) -> Handle {
        self.len += 1;
        let Some(index) = self.first_free else {
            self.slots.push(Slot::Occupied {
                generation: 0,
                value,
            });
            return Handle {
                index: self.slots.len() - 1,
                generation: 0,
            };
        };
        let Slot::Free {
            generation,
            next_free,
        } = self.slots[index]
        else {
            unreachable!("the free list only holds free slots");
        };
        let generation = generation.wrapping_add(1);
        self.first_free = next_free;
        self.slots[index] = Slot::Occupied { generation, value };
        Handle { index, generation }
    }

    // A handle is valid when its slot is occupied by the *same* generation.
    pub fn get(&self, handle: Handle) -> Option<&T> {
        match self.slots.get(handle.index)? {
            Slot::Occupied { generation, value } if *generation == handle.generation => Some(value),
            _ => None,
        }
    }

    pub fn get_mut(&mut self, handle: Handle) -> Option<&mut T> {
        match self.slots.get_mut(handle.index)? {
            Slot::Occupied { generation, value } if *generation == handle.generation => Some(value),
            _ => None,
        }
    }

    // Check first (so a stale handle changes nothing), then swap the slot
    // for a Free one with `mem::replace` to take ownership of the value.
    pub fn remove(&mut self, handle: Handle) -> Option<T> {
        self.get(handle)?;
        let free = Slot::Free {
            generation: handle.generation,
            next_free: self.first_free,
        };
        let Slot::Occupied { value, .. } = std::mem::replace(&mut self.slots[handle.index], free)
        else {
            unreachable!("checked by get above");
        };
        self.first_free = Some(handle.index);
        self.len -= 1;
        Some(value)
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn iter(&self) -> impl Iterator<Item = (Handle, &T)> {
        self.slots
            .iter()
            .enumerate()
            .filter_map(|(index, slot)| match slot {
                Slot::Occupied { generation, value } => Some((
                    Handle {
                        index,
                        generation: *generation,
                    },
                    value,
                )),
                Slot::Free { .. } => None,
            })
    }
}
