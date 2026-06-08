use std::{
    io::{
        self,
        Write,
    },
};

fn find_pascal_triangle(height: usize) -> Vec<Vec<i32>> {
    let mut pascal_triangle: Vec<Vec<i32>> = Vec::with_capacity(height);
    let mut row: Vec<i32> = Vec::with_capacity(height);
    let mut num_one: i32;
    let mut num_two: i32;

    row.push(1);
    pascal_triangle.push(row.clone());

    row.push(1);
    pascal_triangle.push(row.clone());

    for xx in 2..height {
        row.clear();
        row.push(1);

        for xy in 0..(xx - 1) {
            num_one = *pascal_triangle.get(xx - 1).unwrap().get(xy).unwrap();
            num_two = *pascal_triangle.get(xx - 1).unwrap().get(xy + 1).unwrap();

            if (num_one == 1 && num_two == 1) || (num_one == 0 && num_two == 0) {
                row.push(0);
            } else {
                row.push(1)
            }

        }

        row.push(1);
        pascal_triangle.push(row.clone());
    }

    pascal_triangle
}

fn show_triangle(triangle: &Vec<Vec<i32>>) {

    for row in triangle {

        for xi in row {
            print!("{} ", xi);
        }

        println!();
    }

}

fn main() {
    let mut buf: String = String::new();

    print!("Enter the len: ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut buf).unwrap();

    let height: usize = if let Ok(x) = buf.trim().parse() {x} else {0};
    let pascal_triangle: Vec<Vec<i32>> = find_pascal_triangle(height);

    show_triangle(&pascal_triangle);
    println!("pascal_triangle is {:?}", pascal_triangle);
}
