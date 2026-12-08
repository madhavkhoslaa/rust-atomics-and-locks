// Borrows are either mutable or immutable(Duh).
// There can be only 1 mutable reference and multiple immutable ones
// reason being data races
// many mutable threads can cause UBs and the compiler prevents us with that.
// This means that the compiler does not need to take any such situations innto account
// It will assume that they will not happen

// Downsides of the borrowing rules
// When many threads are involved these rules make the communication between the threads
// limited and almost impossible since there is no data structure that can be mutated by
// Multiple threads
// Solution is interior Mutability
// Cell, Refcell, Mutex and RWLock
// GOTO: all_the_cells_and_mutex_and_rwlock.rs

fn main() {
    let mut b: i32 = 10;
    let a: i32 = 11;
    f(&a, &mut b);
}

fn f(a: &i32, b: &mut i32) {
    let before = *a;
    *b += 1;
    let after = *a;
    if before != after {
        println!("reached");
        // Never Happens
        // The compiler can omit this code because this case will never happen
    }
}
