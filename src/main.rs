
use std::io::{self, Write};

// Student information structure
struct Student {
    name: String,
    student_id: String,
    course: String,
}

// Function to get user input
fn get_input(message: &str) -> String {
    let mut input = String::new();

    print!("{}", message);
    io::stdout().flush().unwrap();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    input.trim().to_string()
}

// Function to add a student
fn add_student(students: &mut Vec<Student>) {
    println!("\n===== ADD STUDENT =====");

    let name = get_input("Enter Student Name: ");
    let student_id = get_input("Enter Student ID: ");

    // Check for duplicate Student ID
    if students.iter().any(|s| s.student_id == student_id) {
        println!("Error: Student ID already exists!");
        return;
    }

    let course = get_input("Enter Course: ");

    let student = Student {
        name,
        student_id,
        course,
    };

    students.push(student);

    println!("\nStudent added successfully!");
}

// Function to display all students
fn display_students(students: &[Student]) {
    println!("\n===== STUDENT RECORDS =====");

    if students.is_empty() {
        println!("No student records found.");
        return;
    }

    for (index, student) in students.iter().enumerate() {
        println!("\nStudent #{}", index + 1);
        println!("Name:       {}", student.name);
        println!("Student ID: {}", student.student_id);
        println!("Course:     {}", student.course);
    }
}

// Function to search for a student
fn search_student(students: &[Student]) {
    println!("\n===== SEARCH STUDENT =====");

    let search_id = get_input("Enter Student ID to search: ");

    match students.iter().find(|s| s.student_id == search_id) {
        Some(student) => {
            println!("\nStudent Found!");
            println!("Name:       {}", student.name);
            println!("Student ID: {}", student.student_id);
            println!("Course:     {}", student.course);
        }
        None => {
            println!("\nStudent not found!");
        }
    }
}

// Main function
fn main() {
    let mut students: Vec<Student> = Vec::new();

    loop {
        println!("\n==================================");
        println!(" STUDENT INFORMATION MANAGEMENT");
        println!("==================================");
        println!("1. Add Student");
        println!("2. Display All Students");
        println!("3. Search Student by ID");
        println!("4. Exit");
        println!("==================================");

        let choice = get_input("Enter your choice: ");

        match choice.as_str() {
            "1" => add_student(&mut students),
            "2" => display_students(&students),
            "3" => search_student(&students),
            "4" => {
                println!("\nThank you for using the system!");
                break;
            }
            _ => {
                println!("\nInvalid choice! Please select 1-4.");
            }
        }
    }
}
