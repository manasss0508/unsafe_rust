

// it is safe
fn index(idx:usize, arr: &[u8]) -> Option<u8>{
    if idx < arr.len() {
        unsafe {
            Some(*arr.get_unchecked(idx))
        }
    }else {
        None
    }
}


//S
fn index_unsafe(idx:usize, arr: &[u8]) -> Option<u8>{
    if idx <= arr.len() {
        unsafe {
            Some(*arr.get_unchecked(idx))
        }
    }else {
        None
    }
}

