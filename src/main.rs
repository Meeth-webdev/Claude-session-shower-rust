use std::path::PathBuf;
use std::fs;
use std::env;
use std::error::Error;
use std::time::SystemTime;
use std::cmp::Reverse;
use std::fmt;


#[derive(Debug)]
struct Session {
    project : String,
    size : u64 , 
    modified : SystemTime , 
}


impl fmt::Display for Session {
    
    fn fmt(&self , f: &mut fmt::Formatter) -> fmt::Result {
       write!(f, "{:<10} {:>7} KB  {}", self.age(), self.size / 1024, self.project)
    }

}


impl Session {
    
    fn age(&self) -> String {
        
        let secs = self.modified.elapsed().unwrap_or_default().as_secs();
        if secs < 3600 {
            format!("{}m ago", secs / 60)
        } else if secs < 86400 {
            format!("{}h ago", secs / 3600)
        } else {
            format!("{}d ago", secs / 86400)
        }
    }

}

fn all_sessions (folders : &[PathBuf]) -> Result <Vec<Session> , Box<dyn Error>>{
    let mut sessions = Vec::new();
        
    for folder in folders { // Iterating through every project folder. 
        let project = match folder.file_name() {
            
            Some(name) => name.to_string_lossy().to_string(),
            None => continue,
        };
        
        for entry in fs::read_dir(folder)? {
            let entry = entry?;
            let path = entry.path();
            
            if path.extension().is_some_and(|e| e == "jsonl") {
                let meta = entry.metadata()?;
                sessions.push (
                    Session{
                        project : project.clone(),
                        size : meta.len(),
                        modified : meta.modified()?,
               });
            }
        }
    }

    Ok(sessions)

}

fn limit_taken () -> Result < usize , Box<dyn Error>>  {
    
    // I want to first collect all the strings from the terminal 
    let args : Vec<String> = env::args().collect();
    // I want to make sure that the limit keyword is being used 
    
    if args.get(1).is_some_and(|a| a == "--limit") {
        // I want the value which is present after the limit and return that to the main block. 
        let Some(value) = args.get(2) else {
            
            return Err("-- limit needs a number".into())

        };
        let limit = value.parse::<usize>()?;
        return Ok(limit)

    }

    Ok (10)
}

fn all_folders () -> Result<Vec<PathBuf> , Box<dyn Error>> {
    let home = env::var("HOME")?;
    let root = PathBuf::from(home).join(".claude/projects"); 
    let mut folders = Vec::new();
    
    for entries in fs::read_dir(root)? { // Result here checks if the folder can be opened.
        let entry = entries?; // Result here checks if we can Read the item . 
        let path = entry.path();
        
        if path.is_dir() {
            folders.push(path);
        }
    }

    Ok(folders)
}

fn sort_newest (sessions : &mut[Session]) -> () {
    sessions.sort_by_key(|session| Reverse(session.modified));

}



fn main() -> Result< () , Box<dyn Error>> {
    let limit = limit_taken() ? ;
    let folders = all_folders()?;
    let mut sessions = all_sessions(&folders)?;
    sort_newest(&mut sessions);
    
    for session in sessions.iter().take(limit) {
        println!("{session}");
    }

    Ok(())

}
