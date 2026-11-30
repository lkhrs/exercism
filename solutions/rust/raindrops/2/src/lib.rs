pub fn raindrops(n: u32) -> String {
    const SOUNDS: [(u32, &str); 3] = [(3, "Pling"), (5, "Plang"), (7, "Plong")];

    let sounds: Vec<_> = SOUNDS
        .into_iter()
        .filter_map(|(number, sound)| (n % number == 0).then_some(sound))
        .collect();

    match sounds.as_slice() {
        [] => n.to_string(),
        sounds => sounds.join(""),
    }
}
