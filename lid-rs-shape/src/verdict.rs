//! One function's verdict, composed from the six rules' answers.

use lid_rs::implements;

use crate::{Foreign, Shape, function::Function, rule, spec};

/// One function's [`Shape`]: the verdict the six rules compose, beside the
/// readings of the declaration a rule is stated over.
///
/// Flow is the absence of a failure and nothing else — a body failing none of
/// the six is flow, and one failing any is a leaf — so the verdict and the rule
/// a report names are one answer read two ways.
///
/// The two marks are read beside the verdict and never into it. `flow` comes
/// from the body alone and `marked_flow` from the attributes alone, in the one
/// literal, so a `#[flow]` pin can neither make a leaf flow nor be lost from a
/// leaf's shape — which is what leaves rule P a pinned leaf to report.
#[implements(
    spec::ABodyFailingNoneOfTheSixRulesIsFlow,
    spec::AFlowMarkIsAPinNotAClassification,
)]
pub(crate) fn shape_of(function: &Function, allow_macros: &[String]) -> Shape {
    let failed = first_failed(Foreign(&function.block), allow_macros);
    Shape {
        file: function.file.clone(),
        function: function.sig.ident.to_string(),
        public: is_public(Foreign(&function.vis)),
        flow: failed.is_none(),
        first_failed: failed,
        dispatch_arity: rule::dispatch_arity(Foreign(&function.block)),
        marked_leaf: marked_leaf(Foreign(&function.attrs)),
        marked_flow: marked_flow(Foreign(&function.attrs)),
    }
}

/// The lowest-numbered rule of F1 through F6 the body fails, and none for a
/// body that fails none.
///
/// The order is this list's order, which is the numbers' order: a body failing
/// two rules is named by the first of them, so a report is stable under a body
/// that breaks more than one rule at once. Both halves of F2 answer 2, being
/// one rule cut in two for the two ways it can be broken.
#[implements(spec::TheVerdictNamesTheLowestNumberedRuleTheBodyFailed)]
fn first_failed(body: Foreign<'_, syn::Block>, allow_macros: &[String]) -> Option<u8> {
    [
        (1, rule::fails_f1(body)),
        (2, rule::fails_f2_a_second_decision_structure(body)),
        (2, rule::fails_f2_an_arm_that_is_no_single_call(body)),
        (3, rule::fails_f3(body)),
        (4, rule::fails_f4(body)),
        (5, rule::fails_f5(body)),
        (6, rule::fails_f6(body, allow_macros)),
    ]
    .into_iter()
    .find_map(|(number, failed)| failed.then_some(number))
}

/// Whether the declaration says `pub`, which is half of what rule B is stated
/// over.
///
/// A reading of the declaration and not a rule over it — rule B is given this
/// answer rather than making it — but a wrong answer here is rule B's wrong
/// answer: a reading that called every declaration public would report the
/// private leaves of a slice's `mod.rs`, and one that called none public would
/// report nothing at all. That is why it cites the rule it feeds.
#[implements(spec::AnUnmarkedPublicLeafInASliceModIsAFindingUnderRuleB)]
fn is_public(vis: Foreign<'_, syn::Visibility>) -> bool {
    matches!(&*vis, syn::Visibility::Public(_))
}

/// Whether the declaration carries `#[leaf]`, bare or as `#[lid_rs::leaf]`.
///
/// The mark changes no verdict — the classification is derived from the body,
/// and a mark that could change it would be an opt-out of the derivation — but
/// it is carried on the shape, because the public leaves rule B allowed are
/// counted from the classification and nowhere else. Which spellings are the
/// mark is [`attribute_named`]'s answer, given for both marks at once.
#[implements(
    spec::TheShapeOfAMarkedFunctionCarriesTheMarkSoItIsCounted,
    spec::AQualifiedLidRsLeafMarkReadsAsMarkedLeaf,
)]
fn marked_leaf(attrs: Foreign<'_, [syn::Attribute]>) -> bool {
    attribute_named(attrs, "leaf")
}

/// Whether the declaration carries `#[flow]`, bare or as `#[lid_rs::flow]`.
///
/// The pin rule P reads against the verdict. Like `#[leaf]` it changes no
/// verdict: a mark that made its function flow would be the opt-out the
/// derivation exists to refuse, and would leave rule P no pinned leaf to
/// report. So it is read from the attributes alone and carried on the shape
/// beside the verdict.
#[implements(
    spec::ABareFlowMarkReadsAsMarkedFlow,
    spec::AQualifiedLidRsFlowMarkReadsAsMarkedFlow,
)]
fn marked_flow(attrs: Foreign<'_, [syn::Attribute]>) -> bool {
    attribute_named(attrs, "flow")
}

/// Whether any of the attributes is the mark `name`, written bare — `#[leaf]`
/// — or on the path the pins are exported at — `#[lid_rs::leaf]`.
///
/// One reader for both marks, so that neither spelling can be read for one mark
/// and missed for the other. The qualified spelling is two segments, `lid_rs`
/// and the name, and no other path: a `use` that renamed a pin is a name this
/// pass would have to resolve, and it resolves none.
#[implements(
    spec::TheShapeOfAMarkedFunctionCarriesTheMarkSoItIsCounted,
    spec::AQualifiedLidRsLeafMarkReadsAsMarkedLeaf,
    spec::ABareFlowMarkReadsAsMarkedFlow,
    spec::AQualifiedLidRsFlowMarkReadsAsMarkedFlow,
)]
fn attribute_named(attrs: Foreign<'_, [syn::Attribute]>, name: &str) -> bool {
    attrs.iter().any(|attribute| {
        let path = attribute.path();
        path.is_ident(name)
            || (path.segments.len() == 2 && path.segments[0].ident == "lid_rs" && path.segments[1].ident == name)
    })
}

#[cfg(test)]
mod tests {
    //! The verdict over functions parsed from source: the rule a report names,
    //! flow as the absence of a failure, and the two marks the shape carries,
    //! each in both of the spellings a source can write it in.
    //!
    //! The functions are parsed whole rather than assembled field by field, so
    //! what a test states is what a source could write. The file is a fixture's
    //! and is never read: nothing here touches a filesystem, because a verdict
    //! is composed from tokens alone.

    use std::path::PathBuf;

    use lid_rs::validates;

    use super::*;

    /// A function as the pass reads one, from the source a fixture wrote — a
    /// free function, so it carries no owner.
    fn function(source: &str) -> Function {
        let parsed: syn::ItemFn = syn::parse_str(source).expect("a function the fixture wrote");
        Function {
            file: PathBuf::from("src/hello/mod.rs"),
            vis: parsed.vis,
            attrs: parsed.attrs,
            sig: parsed.sig,
            block: *parsed.block,
            owner: None,
        }
    }

    /// The block a fixture wrote, parsed.
    fn block(source: &str) -> syn::Block {
        syn::parse_str(source).expect("a block the fixture wrote")
    }

    /// A body whose statements are the call forms F1 admits and nothing else.
    const ROUTES: &str = "fn routes() { let read = source(path)?; answer(read) }";

    /// A body doing arithmetic, which fails F1 and is a leaf.
    const WORKS: &str = "fn works() { let total = left + right; answer(total) }";

    /// A body that breaks two rules is reported under the lower-numbered of
    /// them: a literal argument breaks F3 and F5 and is named 3, and a closure
    /// bound by a `let` breaks F1 and F4 and is named 1.
    #[test]
    #[validates(spec::TheVerdictNamesTheLowestNumberedRuleTheBodyFailed)]
    fn the_verdict_names_the_lowest_numbered_rule_the_body_failed() {
        let literal_argument = block("{ record(read, 3)?; }");
        let bound_closure = block("{ let answer = |input| respond(input); answer(read) }");
        assert_eq!(
            (first_failed(Foreign(&literal_argument), &[]), first_failed(Foreign(&bound_closure), &[])),
            (Some(3), Some(1)),
            "the lowest-numbered rule among those the body failed, so a report is stable under a body breaking two",
        );
    }

    /// A body failing none of the six is flow and names no rule; one failing
    /// any is a leaf and names the rule.
    #[test]
    #[validates(spec::ABodyFailingNoneOfTheSixRulesIsFlow)]
    fn a_body_failing_none_of_the_six_rules_is_flow() {
        let routing = shape_of(&function(ROUTES), &[]);
        let working = shape_of(&function(WORKS), &[]);
        assert_eq!(
            ((routing.flow, routing.first_failed), (working.flow, working.first_failed)),
            ((true, None), (false, Some(1))),
            "flow is the absence of a failure, and a leaf's shape names the rule a report names",
        );
    }

    /// The mark is read from the declaration's attributes and carried onto the
    /// shape, which is the only place a reader of the classification can count
    /// the public leaves rule B allowed.
    #[test]
    #[validates(spec::TheShapeOfAMarkedFunctionCarriesTheMarkSoItIsCounted)]
    fn the_shape_of_a_marked_function_carries_the_mark_so_it_is_counted() {
        let read_from_the_attributes = marked_leaf(Foreign(&function("#[leaf] pub fn allowed() { work(input) }").attrs));
        let carried = shape_of(&function("#[leaf] pub fn allowed() { let total = left + right; answer(total) }"), &[]);
        let unmarked = shape_of(&function(WORKS), &[]);
        assert_eq!(
            (read_from_the_attributes, carried.marked_leaf, unmarked.marked_leaf),
            (true, true, false),
            "the mark is read from the attributes and reaches the classification, and an unmarked function carries none",
        );
    }

    /// The shape of the flow body `ROUTES` with `attribute` written on its
    /// declaration, so that fixtures differing in the mark differ in nothing
    /// else.
    fn marked_with(attribute: &str) -> Shape {
        shape_of(&function(&format!("{attribute} {ROUTES}")), &[])
    }

    /// The bare `#[flow]` is read as the flow mark, and the same function
    /// marked `#[leaf]` in its place is not — nor is one carrying an attribute
    /// of another name, one whose `flow` sits under a path other than
    /// `lid_rs`, or one carrying no attribute at all. A reading that set the
    /// mark for every attribute, or that confused the two pins, answers one of
    /// those as marked.
    #[test]
    #[validates(spec::ABareFlowMarkReadsAsMarkedFlow)]
    fn a_bare_flow_mark_reads_as_marked_flow() {
        let read = ["#[flow]", "#[leaf]", "#[inline]", "#[other::flow]", ""].map(|attribute| marked_with(attribute).marked_flow);
        assert_eq!(
            read,
            [true, false, false, false, false],
            "the bare pin is the flow mark; the leaf pin, an unrelated attribute, a `flow` under another path and no attribute are not",
        );
    }

    /// `#[lid_rs::flow]`, the spelling the pins are exported at, is read as the
    /// flow mark too, and the same function marked `#[lid_rs::leaf]` in its
    /// place is not — nor is one whose `flow` sits under a path other than
    /// `lid_rs`. A reading of the bare spelling alone misses the first, and one
    /// that tested the path's last segment alone takes the third.
    #[test]
    #[validates(spec::AQualifiedLidRsFlowMarkReadsAsMarkedFlow)]
    fn a_qualified_lid_rs_flow_mark_reads_as_marked_flow() {
        let read = ["#[lid_rs::flow]", "#[lid_rs::leaf]", "#[other::flow]"].map(|attribute| marked_with(attribute).marked_flow);
        assert_eq!(
            read,
            [true, false, false],
            "the qualified pin is the flow mark; the qualified leaf pin and a `flow` under another path are not",
        );
    }

    /// `#[lid_rs::leaf]` is read as the leaf mark, and the same function marked
    /// `#[lid_rs::flow]` in its place is not — nor is one whose `leaf` sits
    /// under a path other than `lid_rs`. The bare `#[leaf]` is the counted
    /// mark's own validator's; this is the spelling it never writes.
    #[test]
    #[validates(spec::AQualifiedLidRsLeafMarkReadsAsMarkedLeaf)]
    fn a_qualified_lid_rs_leaf_mark_reads_as_marked_leaf() {
        let read = ["#[lid_rs::leaf]", "#[lid_rs::flow]", "#[other::leaf]"].map(|attribute| marked_with(attribute).marked_leaf);
        assert_eq!(
            read,
            [true, false, false],
            "the qualified pin is the leaf mark; the qualified flow pin and a `leaf` under another path are not",
        );
    }
}
