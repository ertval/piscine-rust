pub fn solve_board(minefield: &[&str]) -> Vec<String> {
    if minefield.is_empty() {
        return Vec::new();
    }
    
    let rows = minefield.len();
    let cols = if rows > 0 { minefield[0].len() } else { 0 };
    
    if cols == 0 {
        return vec![String::new()];
    }
    
    // Convert input to a 2D vector of chars for easier manipulation
    let mut board: Vec<Vec<char>> = minefield
        .iter()
        .map(|row| row.chars().collect())
        .collect();
    
    // For each cell, if it's not a mine, calculate the number of adjacent mines
    for row in 0..rows {
        for col in 0..cols {
            if board[row][col] != '*' {
                let mine_count = count_adjacent_mines(&board, row, col, rows, cols);
                if mine_count > 0 {
                    board[row][col] = char::from_digit(mine_count, 10).unwrap();
                } else {
                    board[row][col] = ' ';
                }
            }
        }
    }
    
    // Convert back to vector of strings
    board
        .into_iter()
        .map(|row| row.into_iter().collect())
        .collect()
}

fn count_adjacent_mines(board: &[Vec<char>], row: usize, col: usize, rows: usize, cols: usize) -> u32 {
    let mut count = 0;
    
    // Check all 8 adjacent directions
    let directions = [
        (-1, -1), (-1, 0), (-1, 1),
        (0, -1),           (0, 1),
        (1, -1),  (1, 0),  (1, 1),
    ];
    
    for (dr, dc) in directions.iter() {
        let new_row = row as i32 + dr;
        let new_col = col as i32 + dc;
        
        // Check bounds
        if new_row >= 0 && new_row < rows as i32 && new_col >= 0 && new_col < cols as i32 {
            let new_row = new_row as usize;
            let new_col = new_col as usize;
            
            if board[new_row][new_col] == '*' {
                count += 1;
            }
        }
    }
    
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty_board() {
        assert_eq!(solve_board(&[]), Vec::<String>::new());
    }

    #[test]
    fn test_empty_string() {
        assert_eq!(solve_board(&[""]), vec![""]);
    }

    #[test]
    fn test_all_mines() {
        assert_eq!(solve_board(&["***"]), vec!["***"]);
    }

    #[test]
    fn test_single_mine_centered() {
        let result = solve_board(&["   ", " * ", "   "]);
        let expected = vec!["111", "1*1", "111"];
        assert_eq!(result, expected);
    }

    #[test]
    fn test_mines_in_corners() {
        let result = solve_board(&["*  ", "   ", "  *"]);
        let expected = vec!["*1 ", "121", " 1*"];
        assert_eq!(result, expected);
    }

    #[test]
    fn test_no_mines() {
        let result = solve_board(&["   ", "   ", "   "]);
        let expected = vec!["   ", "   ", "   "];
        assert_eq!(result, expected);
    }

    #[test]
    fn test_single_cell_mine() {
        assert_eq!(solve_board(&["*"]), vec!["*"]);
    }

    #[test]
    fn test_single_cell_empty() {
        assert_eq!(solve_board(&[" "]), vec![" "]);
    }

    #[test]
    fn test_rectangular_board() {
        let result = solve_board(&["* ", "  "]);
        let expected = vec!["*1", "11"];
        assert_eq!(result, expected);
    }

}
