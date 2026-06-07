/// Generate a sysfs file write method.
///
/// # Variants
///
/// - `set_attr!(name)` — writes bytes via `write_file`, accepts `impl AsRef<[u8]>`.
/// - `set_attr!(name -> Type)` — writes a `Display` value formatted via `itoa` (for
///   integer types) or `to_string()` (for other types).
/// - `set_attr!(path = "file/path", name -> Type)` — custom file path.
///
/// # Example
///
/// ```ignore
/// set_attr!(brightness -> u64);            // writes to "brightness" as u64
/// set_attr!("power/control", set_power);   // writes bytes to "power/control"
/// ```
#[macro_export]
macro_rules! set_attr {
    // Custom path + specified type
    (path = $file:expr, $method:ident -> $ty:ty) => {
        pub fn $method(&self, input: $ty) -> $crate::Result<()> {
            let mut buf = $crate::itoa::Buffer::new();
            self.write_file($file, buf.format(input))
        }
    };
    // File name == method name + specified type
    ($method:ident -> $ty:ty) => {
        pub fn $method(&self, input: $ty) -> $crate::Result<()> {
            let mut buf = $crate::itoa::Buffer::new();
            self.write_file(stringify!($method), buf.format(input))
        }
    };
    // Write bytes (generic AsRef<[u8]>)
    ($method:ident) => {
        pub fn $method<B: AsRef<[u8]>>(&self, input: B) -> $crate::Result<()> {
            self.write_file(stringify!($method), input.as_ref())
        }
    };
}

/// Generate a sysfs file write method for a trait (non-public).
///
/// Variants are the same as [`set_attr!`].
#[macro_export]
macro_rules! set_trait_attr {
    (path = $file:expr, $method:ident -> $ty:ty) => {
        fn $method(&self, input: $ty) -> $crate::Result<()> {
            let mut buf = $crate::itoa::Buffer::new();
            self.write_file($file, buf.format(input))
        }
    };
    ($method:ident -> $ty:ty) => {
        fn $method(&self, input: $ty) -> $crate::Result<()> {
            let mut buf = $crate::itoa::Buffer::new();
            self.write_file(stringify!($method), buf.format(input))
        }
    };
    ($method:ident) => {
        fn $method<B: AsRef<[u8]>>(&self, input: B) -> $crate::Result<()> {
            self.write_file(stringify!($method), input.as_ref())
        }
    };
}

/// Generate a sysfs file read method.
///
/// # Variants
///
/// - `attr!(name)` — reads file `name`, parses as `u64`.
/// - `attr!(name -> Type)` — reads file `name`, parses as `Type` (via `parse_file`).
/// - `attr!(name -> String)` — reads file `name`, trims whitespace (via `trim_file`).
/// - `attr!(path = "file/path", name -> Type)` — custom file path to method name mapping.
///
/// # Example
///
/// ```ignore
/// attr!(brightness);                          // → u64
/// attr!(speed -> u32);                        // → u32
/// attr!(address -> String);                   // → String (trimmed)
/// attr!(path = "device/vendor", device_vendor -> String);
/// ```
#[macro_export]
macro_rules! attr {
    // Custom path + String (trimmed) — must precede generic $ty:ty
    (path = $file:expr, $method:ident -> String) => {
        pub fn $method(&self) -> $crate::Result<String> {
            self.trim_file($file)
        }
    };
    // Custom path + specified type
    (path = $file:expr, $method:ident -> $ty:ty) => {
        pub fn $method(&self) -> $crate::Result<$ty> {
            self.parse_file($file)
        }
    };
    // Custom path + default u64
    (path = $file:expr, $method:ident) => {
        attr!(path = $file, $method -> u64);
    };
    // File name == method name + String (trimmed) — must precede generic $ty:ty
    ($method:ident -> String) => {
        pub fn $method(&self) -> $crate::Result<String> {
            self.trim_file(stringify!($method))
        }
    };
    // File name == method name + specified type
    ($method:ident -> $ty:ty) => {
        pub fn $method(&self) -> $crate::Result<$ty> {
            self.parse_file(stringify!($method))
        }
    };
    // File name == method name, default to u64
    ($method:ident) => {
        attr!($method -> u64);
    };
}

/// Generate a sysfs file read method for a trait (non-public).
///
/// Variants are the same as [`attr!`].
#[macro_export]
macro_rules! trait_attr {
    // Custom path + String (trimmed)
    (path = $file:expr, $method:ident -> String) => {
        fn $method(&self) -> $crate::Result<String> {
            self.trim_file($file)
        }
    };
    // Custom path + specified type
    (path = $file:expr, $method:ident -> $ty:ty) => {
        fn $method(&self) -> $crate::Result<$ty> {
            self.parse_file($file)
        }
    };
    // Custom path + default u64
    (path = $file:expr, $method:ident) => {
        trait_attr!(path = $file, $method -> u64);
    };
    // File name == method name + String (trimmed)
    ($method:ident -> String) => {
        fn $method(&self) -> $crate::Result<String> {
            self.trim_file(stringify!($method))
        }
    };
    // File name == method name + specified type
    ($method:ident -> $ty:ty) => {
        fn $method(&self) -> $crate::Result<$ty> {
            self.parse_file(stringify!($method))
        }
    };
    // File name == method name, default to u64
    ($method:ident) => {
        trait_attr!($method -> u64);
    };
}
