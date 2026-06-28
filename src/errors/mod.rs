#[derive(Debug)]
pub enum CopyError {
    In(&'static dyn std::error::Error),
    Out(&'static dyn std::error::Error),
}

fn do_something() -> Result<(), CopyError> {
    println!("this is doing something");
    Ok(())
}

fn main() {
    do_something();
}
