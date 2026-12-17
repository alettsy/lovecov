use std::{cmp, collections::HashMap};

use crate::{
    constants,
    parser::parts::{Function, Line},
};

pub struct FolderData {
    pub name: String,
    pub folders: HashMap<String, Box<FolderData>>,
    pub files: HashMap<String, FileData>,

    pub function_count: u32,
    pub function_hit_count: u32,

    pub line_count: u32,
    pub line_hit_count: u32,
}

#[derive(Clone)]
pub struct FileData {
    pub name: String,
    pub path: Vec<String>,

    pub function_count: u32,
    pub function_hit_count: u32,
    pub functions: Vec<Function>,

    pub line_count: u32,
    pub line_hit_count: u32,
    pub lines: Vec<Line>,
}

impl FileData {
    pub fn new(sf: &str) -> Result<FileData, ()> {
        let mut sf_split: Vec<String> = sf.split(['/', '\\']).map(|s| s.to_string()).collect();

        let name = sf_split.last().ok_or(())?.to_string();

        if name.is_empty() {
            return Err(());
        }

        if sf_split.len() > 1 && sf_split[0].is_empty() {
            sf_split[0] = constants::ROOT_FOLDER_NAME.into();
        }

        let path = &sf_split[..sf_split.len() - 1];

        Ok(FileData {
            name,
            path: path.to_vec(),
            function_count: 0,
            function_hit_count: 0,
            functions: vec![],
            line_count: 0,
            line_hit_count: 0,
            lines: vec![],
        })
    }

    pub fn merge_with(&self, other: &FileData) -> Self {
        let merged_lines = self.merge_lines(&other.lines);
        let merged_functions = self.merge_functions(&other.functions);

        let function_hit_count = merged_functions
            .iter()
            .filter(|f| f.execute_count != 0)
            .count();
        let line_hit_count = merged_lines.iter().filter(|l| l.execute_count != 0).count();

        Self {
            name: self.name.clone(),
            path: self.path.clone(),
            function_count: cmp::max(self.function_count, other.function_count),
            function_hit_count: function_hit_count as u32,
            line_count: cmp::max(self.line_count, other.line_count),
            line_hit_count: line_hit_count as u32,
            functions: merged_functions,
            lines: merged_lines,
        }
    }

    fn merge_lines(&self, other_lines: &[Line]) -> Vec<Line> {
        let mut lines_map: HashMap<u32, &Line> =
            other_lines.iter().map(|item| (item.number, item)).collect();

        let mut lines: Vec<Line> = self
            .lines
            .iter()
            .map(|l| {
                if let Some(matched) = lines_map.remove(&l.number) {
                    l.merge_with(matched)
                } else {
                    l.clone()
                }
            })
            .collect();

        lines_map.values().for_each(|&v| lines.push(v.clone()));
        lines
    }

    fn merge_functions(&self, other_funcs: &[Function]) -> Vec<Function> {
        let mut functions_map: HashMap<String, &Function> = other_funcs
            .iter()
            .map(|item| (item.name.clone(), item))
            .collect();

        let mut functions: Vec<Function> = self
            .functions
            .iter()
            .map(|l| {
                if let Some(matched) = functions_map.remove(&l.name) {
                    l.merge_with(matched)
                } else {
                    l.clone()
                }
            })
            .collect();

        functions_map
            .values()
            .for_each(|&v| functions.push(v.clone()));
        functions
    }

    pub fn full_path(&self) -> String {
        let mut result = self.path.join("/");
        result.push('/');
        result.push_str(&self.name);
        result
    }

    pub fn get_approximate_file_lines(&self) -> u32 {
        let mut line_count = 0;

        for line in &self.lines {
            if line.number > line_count {
                line_count = line.number;
            }
        }

        line_count
    }
}

impl FolderData {
    pub fn new(name: &str) -> FolderData {
        FolderData {
            name: name.to_string(),
            files: HashMap::new(),
            folders: HashMap::new(),
            function_count: 0,
            function_hit_count: 0,
            line_count: 0,
            line_hit_count: 0,
        }
    }

    pub fn post_process(&mut self) {
        for folder in self.folders.values_mut() {
            folder.post_process();

            self.function_count += folder.function_count;
            self.function_hit_count += folder.function_hit_count;
            self.line_count += folder.line_count;
            self.line_hit_count += folder.line_hit_count;
        }

        for file in self.files.values_mut() {
            file.lines.sort_by_key(|a| a.number);
            self.function_count += file.function_count;
            self.function_hit_count += file.function_hit_count;
            self.line_count += file.line_count;
            self.line_hit_count += file.line_hit_count;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_sf_fails() {
        let sf = "";
        let file_data = FileData::new(sf);

        assert!(file_data.is_err());
    }

    #[test]
    fn simple_sf_passes() {
        let sf = "file.txt";
        let file_data = FileData::new(sf);

        assert!(file_data.is_ok());
    }

    #[test]
    fn deep_sf_passes() {
        let sf = "/home/project/file.txt";
        let file_data = FileData::new(sf);

        assert!(file_data.is_ok());
    }

    #[test]
    fn empty_files_merge() {
        let file_data_1 = FileData::new("/home/project/file.txt").unwrap();
        let file_data_2 = FileData::new("/home/project/file.txt").unwrap();

        let merged = file_data_1.merge_with(&file_data_2);

        assert!(merged.function_count == 0);
        assert!(merged.function_hit_count == 0);
        assert!(merged.line_count == 0);
        assert!(merged.line_hit_count == 0);
        assert!(merged.functions.is_empty());
        assert!(merged.lines.is_empty());
    }

    #[test]
    fn populated_files_merge() {
        let file_data_1 = FileData {
            name: "file1.txt".into(),
            path: vec!["home".into(), "project".into()],
            function_count: 2,
            function_hit_count: 1,
            line_count: 344,
            line_hit_count: 1,
            functions: vec![
                Function {
                    name: "function1".into(),
                    line_start: 22,
                    execute_count: 3,
                },
                Function {
                    name: "function2".into(),
                    line_start: 29,
                    execute_count: 0,
                },
            ],
            lines: vec![Line::new(12, 5), Line::new(44, 0), Line::new(65, 0)],
        };

        let file_data_2 = FileData {
            name: "file1.txt".into(),
            path: vec!["home".into(), "project".into()],
            function_count: 2,
            function_hit_count: 1,
            line_count: 330,
            line_hit_count: 2,
            functions: vec![
                Function {
                    name: "function1".into(),
                    line_start: 22,
                    execute_count: 0,
                },
                Function {
                    name: "function2".into(),
                    line_start: 29,
                    execute_count: 1,
                },
            ],
            lines: vec![Line::new(12, 0), Line::new(44, 1), Line::new(65, 10)],
        };

        let merged = file_data_1.merge_with(&file_data_2);

        assert!(merged.function_count == 2);
        assert!(merged.function_hit_count == 2);
        assert!(merged.line_count == 344);
        assert!(merged.line_hit_count == 3);
        assert!(merged.functions.len() == 2);
        assert!(merged.lines.len() == 3);

        let first_line = merged.lines.first().unwrap();
        assert!(first_line.number == 12);
        assert!(first_line.execute_count == 5);

        let last_line = merged.lines.last().unwrap();
        assert!(last_line.number == 65);
        assert!(last_line.execute_count == 10);

        let first_function = merged.functions.first().unwrap();
        assert!(first_function.name == "function1");
        assert!(first_function.line_start == 22);
        assert!(first_function.execute_count == 3);

        let last_function = merged.functions.last().unwrap();
        assert!(last_function.name == "function2");
        assert!(last_function.line_start == 29);
        assert!(last_function.execute_count == 1);
    }

    #[test]
    fn get_approximate_line_count() {
        let file_data = FileData {
            name: "file1.txt".into(),
            path: vec!["home".into(), "project".into()],
            function_count: 10,
            function_hit_count: 5,
            line_count: 344,
            line_hit_count: 245,
            functions: vec![
                Function {
                    name: "function1".into(),
                    line_start: 22,
                    execute_count: 3,
                },
                Function {
                    name: "function2".into(),
                    line_start: 29,
                    execute_count: 1,
                },
            ],
            lines: vec![Line::new(29, 2), Line::new(44, 2), Line::new(12, 5)],
        };

        let approx_count = file_data.get_approximate_file_lines();

        assert!(approx_count == 44);
    }
}
