use colored::Colorize;
use std::io::{self};

enum Action{
    Up,
    Down,
    Left,
    Right
}

impl Action {
    fn new(action_string: &str) -> Self{
        match action_string {
            "w" => Action::Up,
            "s" => Action::Down,
            "a" => Action::Left,
            "d" => Action::Right,
            _ => panic!("Unrecognized action_string: {}", action_string)
        }
    }
    fn to_delta(&self) -> (i32, i32) {
        match self {
            Action::Up => (-1, 0),
            Action::Down => (1, 0),
            Action::Left => (0, -1),
            Action::Right => (0, 1),
        }
    }
}

#[derive(PartialEq, Clone, Copy)]
enum Player{
    Player1,
    Player2
}

#[derive(Clone)]
enum Cell{
    Empty,
    Player1Head,
    Player1Trail,
    Player2Head,
    Player2Trail,
}

struct Board{
    grid: Vec<Vec<Cell>>,
    num_rows: usize,
    num_cols: usize,
    player1_position: (i32, i32),
    player2_position: (i32, i32)
}

impl Board{
    fn new(num_rows: usize, num_cols: usize) -> Self{
        let mut grid = vec![vec![Cell::Empty; num_cols]; num_rows];
        let player1_position = (0, 0);
        let player2_position = (num_rows as i32 - 1, num_cols as i32 - 1);

        grid[player1_position.0 as usize][player1_position.1 as usize] = Cell::Player1Head;
        grid[player2_position.0 as usize][player2_position.1 as usize] = Cell::Player2Head;

        Self {
            grid,
            num_rows,
            num_cols,
            player1_position,
            player2_position,
        }
    }

    fn move_player(&mut self, player: Player, action: Action) {
        match player {
            Player::Player1 => {
                let delta = action.to_delta();
                let new_position = (
                    self.player1_position.0 + delta.0,
                    self.player1_position.1 + delta.1
                );
                self.grid[self.player1_position.0 as usize][self.player1_position.1 as usize] = Cell::Player1Trail;
                self.grid[new_position.0 as usize][new_position.1 as usize] = Cell::Player1Head;
                self.player1_position = new_position;
            }
            Player::Player2 => {
                let delta = action.to_delta();
                let new_position = (
                    self.player2_position.0 + delta.0,
                    self.player2_position.1 + delta.1
                );
                self.grid[self.player2_position.0 as usize][self.player2_position.1 as usize] = Cell::Player2Trail;
                self.grid[new_position.0 as usize][new_position.1 as usize] = Cell::Player2Head;
                self.player2_position = new_position;
            }
        }
    }

    fn render(&self){
        let square = "██";
        let mut grid_string = String::new();
        for i in 0..self.num_rows {
            let mut row_string = String::new();

            for j in 0..self.num_cols {
                match self.grid[i][j]{
                    Cell::Empty => row_string.push_str(&square.black().to_string()),
                    Cell::Player1Head => row_string.push_str(&square.bright_blue().to_string()),
                    Cell::Player1Trail => row_string.push_str(&square.blue().to_string()),
                    Cell::Player2Head => row_string.push_str(&square.bright_red().to_string()),
                    Cell::Player2Trail => row_string.push_str(&square.red().to_string()),
                }

            }

            grid_string.push_str(&row_string);
            grid_string.push('\n');
        }
        println!("{}", grid_string)
    }
}

struct Game{
    board: Board,
    current_player: Player
}

impl Game {

    fn new(num_rows: usize, num_cols: usize) -> Self {
        Self {
            board: Board::new(num_rows, num_cols),
            current_player: Player::Player1
        }
    }

    fn render(&self){
        self.board.render()
    }

    fn play(&mut self){
        self.render();
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read line!");
        let action = Action::new(input.trim());
        self.board.move_player(self.current_player, action);
        self.render();
        if self.current_player == Player::Player1 {
            self.current_player = Player::Player2;
        }
        else{
            self.current_player = Player::Player1;
        }
    }
}

fn main() {
    let mut game = Game::new(20, 20);
    game.play();
}
