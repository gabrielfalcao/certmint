use super::{OIDS, Oid};

pub fn sorted_oids() -> Vec<(Oid, &'static str, Option<&'static str>)> {
    let mut list = OIDS.to_vec();
    list.sort_by(|a, b| a.0.cmp(&b.0));
    list
}


pub fn print_sorted_oids() {
    for (oid, tag, description) in sorted_oids() {
        let desc = if let Some(description) = &description {
            format!("Some(\"{description}\")")
        } else {
            format!("None")
        };
        println!("({oid:#?}, {tag:#?}, {desc}),");
    }
}
