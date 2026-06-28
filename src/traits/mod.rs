use std::fmt::{Debug, Error};

pub trait MyNeatTrait {
    fn clean(&self);
}

impl MyNeatTrait for bool {
    fn clean(&self) {
        println!("cleaned the boolean type")
    }
}

pub fn flatten_ex() {
    let a = [[1, 2, 3], [4, 5, 6]];
    let b = a.iter().flatten();
}


impl Debug for AnyIterable where for <'a> &'a Self::IntoIterator, for <'a> <&'a Self as IntoIterator>::Item: Debug {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result<(), Error>{
        f.debug_list().entries(self).finish()
    }
}