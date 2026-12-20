// Copy of book/ch09-smart-pointers/drills/tests/d04_arena.rs, run against the solution crate.
use ch09_drills_solution::d04_arena::*;

#[test]
fn insert_and_get() {
    let mut arena = Arena::new();
    let sol = arena.insert("Sol");
    let vega = arena.insert("Vega");
    assert_eq!(arena.get(sol), Some(&"Sol"));
    assert_eq!(arena.get(vega), Some(&"Vega"));
    assert_eq!(arena.len(), 2);
    *arena.get_mut(vega).unwrap() = "Vega Prime";
    assert_eq!(arena.get(vega), Some(&"Vega Prime"));
}

#[test]
fn removed_handles_go_stale() {
    let mut arena = Arena::new();
    let sol = arena.insert(String::from("Sol"));
    assert_eq!(arena.remove(sol).as_deref(), Some("Sol"));
    assert_eq!(arena.get(sol), None);
    assert_eq!(arena.remove(sol), None, "removing twice is harmless");
    assert!(arena.is_empty());
}

#[test]
fn reused_slots_dont_answer_to_old_handles() {
    let mut arena = Arena::new();
    let old = arena.insert("Kestrel");
    arena.remove(old);
    let new = arena.insert("Wren"); // reuses the slot
    assert_ne!(old, new, "same slot, different generation");
    assert_eq!(arena.get(old), None, "the stale handle can't see the Wren");
    assert_eq!(arena.get(new), Some(&"Wren"));
    assert_eq!(arena.get_mut(old), None);
    assert_eq!(arena.remove(old), None, "and can't remove it either");
    assert_eq!(arena.len(), 1);
}

#[test]
fn free_slots_are_reused_before_growing() {
    let mut arena = Arena::new();
    let handles: Vec<Handle> = (0..5).map(|i| arena.insert(i)).collect();
    arena.remove(handles[1]);
    arena.remove(handles[3]);
    arena.insert(10);
    arena.insert(11);
    let values: Vec<i32> = arena.iter().map(|(_, v)| *v).collect();
    assert_eq!(values.len(), 5, "no new slots were needed");
    assert!(values.contains(&10) && values.contains(&11));
    arena.insert(12);
    assert_eq!(arena.len(), 6);
}

#[test]
fn iter_yields_live_values_with_working_handles() {
    let mut arena = Arena::new();
    let a = arena.insert('a');
    let b = arena.insert('b');
    let c = arena.insert('c');
    arena.remove(b);
    let live: Vec<(Handle, char)> = arena.iter().map(|(h, v)| (h, *v)).collect();
    assert_eq!(live, [(a, 'a'), (c, 'c')]);
    for (handle, value) in arena.iter() {
        assert_eq!(arena.get(handle), Some(value));
    }
}
