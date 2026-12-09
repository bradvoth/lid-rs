//! An edge whose `line` is given the file name: the value is still checked
//! against the static's type.

const _: () = {
    #[::lid_rs::__private::unregistered(::lid_rs::IMPLEMENTATIONS)]
    #[linkme(crate = ::lid_rs::__private::linkme)]
    static EDGE: ::lid_rs::Edge = ::lid_rs::Edge {
        spec: "unregistered::probe",
        item: "unregistered::probe",
        file: file!(),
        line: file!(),
    };
};

fn main() {}
