use std::ptr;

pub struct Vec<T> {
    ptr: *mut T,
    len: usize,
    cap: usize,
}

// this implementation does not correctly handle zero-sized types.
impl<T> Vec<T>  {
    pub fn push(&mut self, ele: T) {
        if self.len == self.cap {
            //self.reallocate();
        }
        unsafe {
            ptr::write(self.ptr.add(self.len),ele);
            self.len += 1;
        }
    }

    // complete safe rust but it is completely unsound
    fn make_room(&mut self) {
        // grow the capacity
        self.cap +=1;
    }
}
