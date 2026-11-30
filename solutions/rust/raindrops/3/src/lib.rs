pub fn raindrops(n: u32) -> String {
    const SOUNDS: [(u32, &str); 3] = [(3, "Pling"), (5, "Plang"), (7, "Plong")];

    let sounds: String = SOUNDS
        .into_iter()
        .filter_map(|(number, sound)| n.is_multiple_of(number).then_some(sound))
        .collect();

    match sounds.is_empty() {
        true => n.to_string(),
        false => sounds,
    }
}
