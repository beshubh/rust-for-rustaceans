// use std::str::pattern::Pattern;

fn main() {
    // let mut x;
    // // assert_eq!(x, 42);

    // x = 42;

    // let y = &x;
    // println!("{}, {}", x, y);
    // x = 43;

    // // assert_eq!(*y, 43);
    // let x1 = 42;
    // let y1 = Box::new(84);
    // {
    //     let z = (x1, y1);
    // }
    // let x2 = x1;
    // let y2 = y1;
    // let x = 42;
    // let mut y = &x;
    // let z = &mut y;
    // let mut a = 10;
    // *z = &mut a;

    // let mut s = Box::new(42);
    // replace_with_84(&mut s);
    // println!("{}", s);

    // let mut x = Box::new(42);
    // let r = &x;
    // if rand() > 0.5 {
    //     println!("{}", r);
    //     *x = 84;
    //     println!("{}", r);
    // } else {
    //     println!("{}", r);
    // }

    // let mut x = Box::new(42);
    // let mut z = &x;
    // for i in 0..10 {
    //     println!("{}", z);
    //     x = Box::new(i);
    //     z = &x;
    // }
    // println!("last dance: {}", z);

    // struct MutStr<'a, 'b> {
    //     s: &'a mut &'b str,
    // }

    // let mut s = "hello";
    // *MutStr { s: &mut s }.s = "world";
    // println!("{}", s);

    let a = [[1, 2, 3], [4, 5, 6]];
    let b = a.iter().flatten();
    println!("{:?}", b);
}

fn rand() -> f32 {
    10.6
}

fn cache(input: &i32, sum: &mut i32) {
    *sum = *input + *input;
    assert_eq!(*sum, 2 * *input);
}

fn noalias(input: &i32, output: &mut i32) {
    // compilar can safely assume that input and output are two different
    // references because you cannot have shared reference and mutable reference
    // to the same value at the same time.
    if *input == 1 {
        *output = 2;
    }
    if *input != 1 {
        *output = 3;
    }
}

fn replace_with_84(s: &mut Box<i32>) {
    // not okay
    // let was = s;
    // this is okay
    let was = std::mem::take(s);
    // *s = was;

    let mut r = Box::new(84);
    std::mem::swap(s, &mut r);
    assert_ne!(*r, 84);
}

struct StrSplit<'s, 'p> {
    // if there weren't two lifetimes 's, 'p here
    // str_before would be impossible to write
    // befcause string produced by next would have to have
    // lifetime of document and delimeter, delimeter's lifetime in str_before
    // function ends in the str_before function itself.
    document: &'s str,
    delimeter: &'p str,
}

impl<'s, 'p> Iterator for StrSplit<'s, 'p> {
    type Item = &'s str;
    fn next(&mut self) -> Option<Self::Item> {
        todo!();
    }
}
fn str_before(s: &str, c: char) -> Option<&str> {
    StrSplit {
        document: s,
        delimeter: &c.to_string(),
    }
    .next()
}

// impl String {
//     pub fn contains<T: Pattern>(&self, p: T) -> bool {
//         p.is_contained_in(&self)
//     }
// }

// impl String {
//     pub fn contains(&self, p: &dyn Pattern) -> bool {
//         p.is_contained_in(&*&self)
//     }
// }

trait Animal {
    fn walk(&self);

    fn talk(&self) -> &str;
}

struct Turtle<'a> {
    name: &'a str,
}

impl<'a> Animal for Turtle<'a> {
    fn talk(&self) -> &str {
        return "I am turtle";
    }
    fn walk(&self) {
        println!("I am a turtle, my name is: {}", self.name)
    }
}
