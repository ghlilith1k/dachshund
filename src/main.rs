/*

 main.rs - v0.0.1-alpha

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

/* modules needed for dachshund */
mod drawingapi;
mod inputhandling;
mod entrydiscovery;
mod screenclear;

/* dependencies */
use std::{

    env

};
use crate::{
    
    inputhandling::get_input as get_input,
    inputhandling::start_raw_mode as start_raw_mode,
    inputhandling::stop_raw_mode as stop_raw_mode,
    drawingapi::terminal_draw as terminal_draw,
    entrydiscovery::entries_scan as entries_scan,
    screenclear::clear_screen as clear_screen

};

/* embedded strings */
const HELP_MESSAGE: &str = 
    
    "
    \rusage:\r
    \r - quit        (q): terminates the program.\r
    \r - help        (h): prints this message.\r
    \r - down arrow:      select bottom entry.\r
    \r - up arrow:        select top entry.\r
    \r - enter:           interact with entry.\r
    \r - escape:          go back.\r
    \r - create:     (c): create file/directory.\r
    \r - rename:     (r): rename file/directory.\r
    \r - delete:     (d): delete file/directory.\r
    \r"

;

const KEYBINDS_STRING: &str = 
    
    "
    q: quit, h: help, c: create, r: rename, d: delete
    "

;

const CONFIG_DIRECTORY: &str = 
    
    "
    .dachshund/
    "

;

const CONFIG_FILE: &str = 
    
    "
    dachshund.toml
    "

;

const LOG_FILE: &str = 
    
    "
    logs.txt
    "

;

/* main execution flux */
fn main() {
    
    /* starts terminal raw mode and clears screen */
    start_raw_mode();
    clear_screen();

    /* scan and initializes Entries struct for directories and files vector accessing*/
    let entries = entries_scan();

    /* gets and prints current directory */
    let current_directory = env::current_dir().unwrap();
    let current_directory = current_directory.to_str().unwrap();
    println!("\x1b[1m{}\x1b[0m\r\n", current_directory);

    /* prints current directories entries */
    terminal_draw("directories", entries.directories);

    /* prints current files entries  */
    terminal_draw("files", entries.files);

    /* checks pressed key in a loop till exited/errored */
    loop {
        
        match get_input() {
            
            /* exits program is key Q is pressed */
            'q' => {
                
                break
            
            }

            /* prints help message if key H is pressed */
            'h' => {
                
                println!("{}", HELP_MESSAGE);
                break
            
            }
            
            /* does nothing when non-registered key is pressed */
            _ => {}
        }

    }
    
    /* cleanup */
    println!("exiting...\r");
    stop_raw_mode();
    return

}
