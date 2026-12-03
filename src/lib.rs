use std::{
    fs::File,
    io::{self, BufRead, BufReader},
};
//TODO: Move this to helper library and write a new method that returns an array isntead.
fn ints_from_file(filename: &str) -> io::Result<Vec<i32>> {
    let file = File::open(filename)?;
    let buffer = BufReader::new(file);
    buffer
        .lines()
        .map(|line| {
            line?
                .parse::<i32>()
                .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::ints_from_file;
    use test_files::TestFiles;

    #[test]
    fn ints_from_file_accepts_multiple_numbers() {
        //Arrange
        let contents = "1\n\
            2\n\
            3";
        let temp_dir = TestFiles::new();
        temp_dir.file("test.txt", contents);
        let path = temp_dir.path().join("test.txt");
        //Act
        let result = ints_from_file(&path.to_string_lossy());
        //Assert
        assert_eq!(result.map_err(|err| err.to_string()), Ok(vec![1, 2, 3]));
    }
}
