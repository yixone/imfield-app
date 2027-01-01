use chrono::{DateTime, Utc};
use imfield_snowflake::FlakeId;

use crate::{common::types::Color, domains::FileStatus};

#[derive(Debug, Default)]
enum PatchField<T> {
    Set(T),

    #[default]
    Skip,
}

macro_rules! patch_dto {
    (
        $patch_ident: ident {
            $(
                $field_ident: ident : $field_ty: ty
            ),* $(,)?
        }
    ) => {
        #[derive(Debug, Default)]
        pub struct $patch_ident {
            $(
                $field_ident: $crate::db::patches::PatchField<$field_ty>
            ),*
        }

        impl $patch_ident {
            pub fn new() -> Self {
                Self::default()
            }

            pub fn apply_sqlx_as<'a, F, FO>(&'a self, qb: &mut sqlx::QueryBuilder<'a, sqlx::sqlite::Sqlite>, as_fn: F) -> usize
            where
                F: Fn(&str) -> FO,
                FO: AsRef<str>
            {
                let mut sets = 0_usize;
                $(
                    if let PatchField::Set(s) = &self.$field_ident {
                        qb.push(as_fn(stringify!($field_ident)).as_ref());
                        qb.push(" = ");
                        qb.push_bind(s);
                        sets += 1;
                    }
                )*

                sets
            }

            pub fn apply_sqlx<'a>(&'a self, qb: &mut sqlx::QueryBuilder<'a, sqlx::sqlite::Sqlite>) -> usize {
                self.apply_sqlx_as(qb, |s| s.to_string())
            }

            paste::paste! {
                $(
                    pub fn [<with_ $field_ident>](mut self, i: $field_ty) -> Self {
                        self.$field_ident = $crate::db::patches::PatchField::Set(i);
                        self
                    }
                )*
            }
        }
    };
}

patch_dto! {
    AssetPatch {
        color: Option<Color>,
        thumbhash: Option<Vec<u8>>,
        title: Option<String>,
        caption: Option<String>,
        source_url: Option<String>,
        deleted_at: Option<String>,
        parent_id: Option<FlakeId>
    }
}

patch_dto! {
    AssetJobsPatch {
        meta_extracted_at: Option<DateTime<Utc>>,
        sidecars_generated_at: Option<DateTime<Utc>>,
    }
}

patch_dto! {
    FilePatch {
        status: FileStatus,
        use_sidecars: bool,
        duration_ms: Option<i64>,
        width: Option<u32>,
        height: Option<u32>
    }
}
