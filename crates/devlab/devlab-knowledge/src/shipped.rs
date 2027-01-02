//! The definitions that ship inside the program, so that a portable copy needs no extra folder.

/// The name of the profile they belong to.
pub const FOUNDATION: &str = "Cindrix Foundation conventions";

pub const DEFINITIONS: [(&str, &str); 15] = [
    (
        "Assured Routine Work.md",
        include_str!("../../adapters/foundation/mappings/Assured Routine Work.md"),
    ),
    (
        "Chance Roll.md",
        include_str!("../../adapters/foundation/mappings/Chance Roll.md"),
    ),
    (
        "Chance.md",
        include_str!("../../adapters/foundation/mappings/Chance.md"),
    ),
    (
        "Circumstance Roll.md",
        include_str!("../../adapters/foundation/mappings/Circumstance Roll.md"),
    ),
    (
        "Circumstance.md",
        include_str!("../../adapters/foundation/mappings/Circumstance.md"),
    ),
    (
        "Condition Penalty.md",
        include_str!("../../adapters/foundation/mappings/Condition Penalty.md"),
    ),
    (
        "D100 Resolution.md",
        include_str!("../../adapters/foundation/mappings/D100 Resolution.md"),
    ),
    (
        "Extended Task.md",
        include_str!("../../adapters/foundation/mappings/Extended Task.md"),
    ),
    (
        "Foundation Check.md",
        include_str!("../../adapters/foundation/mappings/Foundation Check.md"),
    ),
    (
        "Injury Penalty.md",
        include_str!("../../adapters/foundation/mappings/Injury Penalty.md"),
    ),
    (
        "Opposed Check.md",
        include_str!("../../adapters/foundation/mappings/Opposed Check.md"),
    ),
    (
        "Penalty Stacking.md",
        include_str!("../../adapters/foundation/mappings/Penalty Stacking.md"),
    ),
    (
        "README.md",
        include_str!("../../adapters/foundation/mappings/README.md"),
    ),
    (
        "Resolution Inventory.md",
        include_str!("../../adapters/foundation/mappings/Resolution Inventory.md"),
    ),
    (
        "Stress Penalty.md",
        include_str!("../../adapters/foundation/mappings/Stress Penalty.md"),
    ),
];

#[cfg(test)]
mod tests {
    #[test]
    fn every_definition_in_the_folder_ships() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../adapters/foundation/mappings");
        let mut there: Vec<_> = std::fs::read_dir(dir)
            .unwrap()
            .map(|f| f.unwrap().file_name().into_string().unwrap())
            .collect();
        there.sort();
        assert_eq!(there, super::DEFINITIONS.map(|d| d.0));
    }
}
