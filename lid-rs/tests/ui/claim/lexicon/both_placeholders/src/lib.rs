//! A verb whose one template binds both placeholders: `{owner}` wins over
//! `{object}`, so the verb is a failure verb requiring a variant object,
//! whatever else its templates bind.
//!
//! The claim below names a type, not a variant, as its response object.
//! Today any link satisfies a verb whose signature is a shape; once the
//! object's form is read from the templates, a failure verb without a
//! variant object fails to compile.

/// When the [`Case`] closes, the run shall conclude the [`Report`].
#[derive(lid_rs::Spec)]
pub struct AClaimTakingAVerbThatBindsBothPlaceholders;
