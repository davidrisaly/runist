pub mod sig;

#[macro_export]
macro_rules! impl_from {
    ($target_type:ty {$($target_name:ident => $origin:path),+}) => {
        $(
            impl From<$origin> for $target_type {
                fn from(_value: $origin) -> Self {
                    Self::$target_name
                }
            }
        )+
    };
}
