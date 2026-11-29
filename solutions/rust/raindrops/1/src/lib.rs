pub fn raindrops(n: u32) -> String {
    let mut result = Vec::new();

    const SOUNDS: [(u32, &str); 3] = [(3, "Pling"), (5, "Plang"), (7, "Plong")];

    for (number, sound) in SOUNDS {
        match n % number {
            0 => result.push(sound),
            _ => (),
        }
    }

    if result.is_empty() {
        n.to_string()
    } else {
        result.join("")
    }
}
