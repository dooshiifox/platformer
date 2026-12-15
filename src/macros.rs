#[macro_export]
macro_rules! component(
    ($vis:vis) => {
        compile_error!("Doc comments are required");
    };
    (struct) => {
        compile_error!("Doc comments are required");
    };

    ($(#[$meta:meta])+ $vis:vis struct $name:ident;) => {
        #[derive(
            Component,
            Reflect,
            Clone,
            Copy,
            Debug,
            Default,
            PartialEq,
            Eq,
            Hash,
            PartialOrd,
            Ord,
        )]
        $(#[$meta])+
        $vis struct $name;
    };

    ($(#[$meta:meta])+ $vis:vis struct $name:ident($field_vis:vis $field:path);) => {
        #[derive(
            Component,
            Reflect,
            Debug,
            Deref,
            DerefMut
        )]
        $(#[$meta])+
        $vis struct $name($field_vis $field);
    };
);

#[macro_export]
macro_rules! resource(
    ($vis:vis) => {
        compile_error!("Doc comments are required");
    };
    (struct) => {
        compile_error!("Doc comments are required");
    };

    ($(#[$meta:meta])+ $vis:vis struct $name:ident($(#[$field_meta:meta])* $field_vis:vis $field:path);) => {
        #[derive(
            Resource,
            Reflect,
            Debug,
            Deref,
            DerefMut
        )]
        $(#[$meta])+
        $vis struct $name(
            $(#[$field_meta])*
            $field_vis $field
        );
    };
);
