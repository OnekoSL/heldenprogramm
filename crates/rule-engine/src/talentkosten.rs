use heldenprogramm_domain::Steigerungsspalte;

pub const AKTIVIERUNGSKOSTEN: [i32; 9] = [1, 1, 2, 3, 4, 5, 8, 10, 20];

pub const TALENTKOSTEN: [[i32; 9]; 20] = [
    [1, 1, 2, 2, 3, 4, 6, 8, 16],
    [1, 2, 4, 6, 7, 9, 14, 18, 35],
    [1, 3, 6, 9, 12, 15, 22, 30, 60],
    [2, 4, 8, 13, 17, 21, 32, 42, 85],
    [4, 6, 11, 17, 22, 28, 41, 55, 110],
    [5, 7, 14, 21, 27, 34, 50, 70, 140],
    [6, 8, 17, 25, 33, 41, 60, 85, 165],
    [8, 10, 19, 29, 39, 48, 75, 95, 195],
    [9, 11, 22, 34, 45, 55, 85, 110, 220],
    [11, 13, 25, 38, 50, 65, 95, 125, 250],
    [12, 14, 28, 43, 55, 70, 105, 140, 280],
    [14, 16, 32, 47, 65, 80, 120, 160, 320],
    [15, 17, 35, 51, 70, 85, 130, 175, 350],
    [17, 19, 38, 55, 75, 95, 140, 190, 380],
    [19, 21, 41, 60, 85, 105, 155, 210, 410],
    [20, 22, 45, 65, 90, 110, 165, 220, 450],
    [22, 24, 48, 70, 95, 120, 180, 240, 480],
    [24, 26, 51, 75, 105, 130, 195, 260, 510],
    [25, 27, 55, 80, 110, 135, 210, 270, 550],
    [27, 29, 58, 85, 115, 145, 220, 290, 580],
];

pub(super) const fn spaltenindex(spalte: Steigerungsspalte) -> usize {
    match spalte {
        Steigerungsspalte::APlus => 0,
        Steigerungsspalte::A => 1,
        Steigerungsspalte::B => 2,
        Steigerungsspalte::C => 3,
        Steigerungsspalte::D => 4,
        Steigerungsspalte::E => 5,
        Steigerungsspalte::F => 6,
        Steigerungsspalte::G => 7,
        Steigerungsspalte::H => 8,
    }
}

pub fn aktivierungskosten(spalte: Steigerungsspalte) -> i32 {
    AKTIVIERUNGSKOSTEN[spaltenindex(spalte)]
}

pub fn steigerungskosten(zielwert: i32, spalte: Steigerungsspalte) -> Option<i32> {
    (1..=20)
        .contains(&zielwert)
        .then(|| TALENTKOSTEN[(zielwert - 1) as usize][spaltenindex(spalte)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tabelle_enthaelt_aktivierung_und_alle_zwanzig_zielwerte() {
        assert_eq!(AKTIVIERUNGSKOSTEN, [1, 1, 2, 3, 4, 5, 8, 10, 20]);
        assert_eq!(TALENTKOSTEN.len(), 20);
        assert_eq!(steigerungskosten(1, Steigerungsspalte::APlus), Some(1));
        assert_eq!(steigerungskosten(20, Steigerungsspalte::H), Some(580));
        assert_eq!(steigerungskosten(21, Steigerungsspalte::H), None);
    }
}
