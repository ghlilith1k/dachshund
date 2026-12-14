/*

 entrydiscovery.rs - v0.0.1-alpha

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

/* dependencies */
use std::{
    
    fs,
    env,
    path::Path,

};
use glob::glob;

/* directories and files vectors */
pub struct Entries {
    
    pub directories: Vec<String>,
    pub files: Vec<String>

}

/* entry scanning */
pub fn entries_scan() -> Entries {
        
    /* all entries path initialization */
    let mut directories_vector: Vec<String> = Vec::new();
    let mut files_vector: Vec<String> = Vec::new();
    let mut current_directory = env::current_dir().unwrap();
    let prefix = env::current_dir().unwrap();
    let prefix = prefix.to_str().unwrap();
    current_directory.push("*");
    let current_directory = current_directory.to_str().unwrap();
    let scanned_entries = glob(current_directory).expect("failed to scan for entries");
        
    /* checks for all entries in the glob pattern */
    for entry in scanned_entries {
        
        let entry = entry.unwrap();
        let entry = entry.to_str().unwrap();
        let entry = Path::new(entry);
            
        /* if the entry is a directory, it adds it to the directories vector */
        if entry.is_dir() {
            
            let entry = entry.to_str().unwrap().to_string();
            let entry = entry.strip_prefix(prefix).unwrap();
            let entry = entry.strip_prefix("/").unwrap();
            let entry = entry.to_string();
            directories_vector.push(entry);
        
        } 
        
        /* if instead the entry is not a directory (so a file), it adds it to the files vector */
        else {
            
            let entry = entry.to_str().unwrap().to_string();
            let entry = entry.strip_prefix(prefix).unwrap();
            let entry = entry.strip_prefix("/").unwrap();
            let entry = entry.to_string();
            files_vector.push(entry)
        
        }

    }

    /* adds both directories and files vectors to the Entries struct directories and files vectors for public access */
    return Entries { directories: directories_vector, files: files_vector }

}