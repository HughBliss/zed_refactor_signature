use zed_extension_api::{self as zed};

struct RefSignExtension;

impl zed::Extension for RefSignExtension {
    fn new() -> Self
    where
        Self: Sized,
    {
        todo!()
    }
}

zed::register_extension!(RefSignExtension);
