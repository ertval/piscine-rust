pub fn diagonals(player: char, table: [[char; 3]; 3]) -> bool {
    // main diagonal
    if table[0][0] == player && table[1][1] == player && table[2][2] == player {
        return true;
    }
    // anti diagonal
    if table[0][2] == player && table[1][1] == player && table[2][0] == player {
        return true;
    }
    false
}

pub fn horizontal(player: char, table: [[char; 3]; 3]) -> bool {
    for r in 0..3 {
        if table[r][0] == player && table[r][1] == player && table[r][2] == player {
            return true;
        }
    }
    false
}

pub fn vertical(player: char, table: [[char; 3]; 3]) -> bool {
    for c in 0..3 {
        if table[0][c] == player && table[1][c] == player && table[2][c] == player {
            return true;
        }
    }
    false
}

pub fn tic_tac_toe(table: [[char; 3]; 3]) -> String {
    if diagonals('O', table) || horizontal('O', table) || vertical('O', table) {
        return "player O won".to_string();
    }
    if diagonals('X', table) || horizontal('X', table) || vertical('X', table) {
        return "player X won".to_string();
    }
    "tie".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basics() {
        assert_eq!(tic_tac_toe([['O', 'X', 'O'], ['O', 'P', 'X'], ['X', '#', 'X']]), "tie");
        assert_eq!(tic_tac_toe([['X', 'O', 'O'], ['X', 'O', 'O'], ['#', 'O', 'X']]), "player O won");
        let diag = [['O', 'O', 'X'], ['O', 'X', 'O'], ['X', '#', 'X']];
        assert_eq!(tic_tac_toe(diag), "player X won");
    }
}
