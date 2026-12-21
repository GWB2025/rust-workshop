fn mark(mut label: String) -> String {
    label.push_str("-A");
    label
}

fn main() {
    let run = 17_u32;
    let serial = run;
    let draft = String::from("coil");
    let archive = draft.clone();
    let final_name = mark(draft);
    println!("{run} {serial} {archive} {final_name}");
}
