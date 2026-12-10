/*

 inputhandling.rs - v0.0.1-alpha

 Dachshund, a minimal CLI file manager written in Rust.
 Copyright (C) 2026 ghlilith1k

 This program is free software; you can redistribute it and/or modify
 it under the terms of the GNU General Public License as published by
 the Free Software Foundation; version 2 of the License only.

 This program is distributed in the hope that it will be useful,
 but WITHOUT ANY WARRANTY; without even the implied warranty of
 MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 GNU General Public License for more details.

 You should have received a copy of the GNU General Public License along
 with this program; if not, write to the Free Software Foundation, Inc.,
 51 Franklin Street, Fifth Floor, Boston, MA 02110-1301 USA.

*/

/* dependencies needed for input handling */
use crossterm::{
    terminal,
    event::{
        read,
        Event,
        KeyCode
    }
};

/* 
 input checker
 checks pressed key
 if a certain key is pressed, return that key to function
*/
pub fn get_input() -> char {
    if let Ok(Event::Key(current)) = read() {
        if current.code == KeyCode::Char('q') {
            return 'q'
        } else if current.code == KeyCode::Char('h') {
            return 'h'
        } else {
            return '_'
        }
    } else {
        return '_'
    }
}

/* 
 terminal raw mode starter
 checks if terminal raw mode started successfully
*/
pub fn start_raw_mode() {
    match terminal::enable_raw_mode() {
        Ok(_) => {}
        Err(error) => {
            println!("couldn't start terminal raw mode: {}", error)
        }
    }
}

/* same as above, but this time for stopping terminal raw mode */
pub fn stop_raw_mode() {
    match terminal::disable_raw_mode() {
        Ok(_) => {}
        Err(error) => {
            println!("couldn't stop terminal raw mode: {}", error)
        }
    }
}