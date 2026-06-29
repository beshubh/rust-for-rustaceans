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


fn print_length<T: AsRef<str>>(text: T) {
    let t = text.as_ref();
    println!("Length is: {}", t.len());
}


struct Username {
    value: String
}

impl AsRef<str> for Username {
    fn as_ref(&self) -> &str {
        &self.value
    }
}

impl AsRef<[u8]> for Username {
    fn as_ref(&self) -> &[u8] {
        self.value.as_bytes()
    }
}

fn main() {
    print_length(Username { value: "Shubham".into()});
}
