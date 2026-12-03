//! What zuffi v0.1.0 cannot carry (its design, §7.3), beside what it can.
//! The generated bindings bind the supported items and leave each of the
//! others out with a comment naming why.
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, SystemTime};

uniffi::setup_scaffolding!();

/// Supported: bound.
#[uniffi::export]
pub fn plain(x: u32) -> u32 {
    x
}

/// R reserved words and names that are not syntactic in R are quoted.
#[uniffi::export]
pub fn next(repeat: bool) -> bool {
    repeat
}

/// A default value: the argument is bound without it.
#[uniffi::export(default(x = 3))]
pub fn with_default(x: i32) -> i32 {
    x
}

#[uniffi::export]
pub async fn later() -> u8 {
    1
}

#[uniffi::export]
pub fn when() -> SystemTime {
    SystemTime::UNIX_EPOCH
}

#[uniffi::export]
pub fn how_long(d: Duration) -> u64 {
    d.as_secs()
}

#[uniffi::export]
pub fn int_keys(m: HashMap<u32, String>) -> u32 {
    m.len() as u32
}

#[uniffi::export]
pub fn fill(buf: &mut [u8]) {
    buf.fill(0);
}

#[uniffi::export]
pub fn read(buf: &[u8]) -> u32 {
    buf.len() as u32
}

/// A record with a field zuffi cannot carry, and a function that uses it.
#[derive(uniffi::Record)]
pub struct Event {
    pub name: String,
    pub at: SystemTime,
}

#[uniffi::export]
pub fn event_name(e: Event) -> String {
    e.name
}

/// A record whose field is a supported record.
#[derive(uniffi::Record)]
pub struct Wrapper {
    pub inner: Inner,
}

#[derive(uniffi::Record)]
pub struct Inner {
    pub function: u8,
}

#[uniffi::export]
pub fn wrapper_value(w: Wrapper) -> u8 {
    w.inner.function
}

/// A recursive enum.
#[derive(uniffi::Enum)]
pub enum Tree {
    Leaf { value: i32 },
    Node { left: Box<Tree>, right: Box<Tree> },
}

/// A variant field called `variant`.
#[derive(uniffi::Enum)]
pub enum Tagged {
    One { variant: u8 },
}

#[derive(uniffi::Enum)]
pub enum Unit {
    A,
    B,
}

/// An error whose variants carry nothing, and is not flat.
#[derive(Debug, uniffi::Error)]
pub enum OnlyUnits {
    First,
    Second,
}

impl std::fmt::Display for OnlyUnits {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for OnlyUnits {}

#[uniffi::export]
pub fn unit_or_fail(u: Unit) -> Result<Unit, OnlyUnits> {
    match u {
        Unit::A => Ok(Unit::B),
        Unit::B => Err(OnlyUnits::Second),
    }
}

/// A callback interface.
#[uniffi::export(callback_interface)]
pub trait Logger: Send + Sync {
    fn log(&self, message: String);
}

#[uniffi::export]
pub fn log_with(logger: Box<dyn Logger>) {
    logger.log("hi".to_string());
}

/// A trait object.
#[uniffi::export]
pub trait Area: Send + Sync {
    fn area(&self) -> f64;
}

struct Square;

impl Area for Square {
    fn area(&self) -> f64 {
        1.0
    }
}

#[uniffi::export]
pub fn square() -> Arc<dyn Area> {
    Arc::new(Square)
}

/// An object with trait methods and one async method.
#[derive(uniffi::Object, Debug)]
#[uniffi::export(Debug)]
pub struct Thing {
    n: u32,
}

#[uniffi::export]
impl Thing {
    #[uniffi::constructor]
    pub fn new() -> Arc<Self> {
        Arc::new(Thing { n: 1 })
    }

    pub fn n(&self) -> u32 {
        self.n
    }

    pub async fn n_later(&self) -> u32 {
        self.n
    }
}
