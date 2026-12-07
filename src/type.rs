
// 1. INTEGER TYPES
fn main() {
    let a: i8 = -10;
    let b: i16 = 1000;
    let c: i32 = 50000;
    let d: i64 = 100000;
    let e: i128 = 1000000;
    let f: isize = 100;

    let g: u8 = 255;
    let h: u16 = 1000;
    let i: u32 = 50000;
    let j: u64 = 100000;
    let k: u128 = 1000000;
    let l: usize = 100;

    println!("Integer types: {}, {}, {}, {}, {}, {}", a, b, c, d, e, f);
    println!("Unsigned types: {}, {}, {}, {}, {}, {}", g, h, i, j, k, l);


    // 2. FLOATING POINT TYPES
    let price: f32 = 99.50;
    let salary: f64 = 45000.75;

    println!("Price: {}", price);
    println!("Salary: {}", salary);


    // 3. BOOLEAN TYPE
    let is_active: bool = true;
    let is_logged_in: bool = false;

    println!("Active: {}", is_active);
    println!("Logged in: {}", is_logged_in);


    // 4. CHARACTER TYPE
    let letter: char = 'A';
    let symbol: char = '₹';
    let emoji: char = '😊';

    println!("Letter: {}", letter);
    println!("Symbol: {}", symbol);
    println!("Emoji: {}", emoji);


    // 5. TUPLE
    let person: (i32, f64, char) = (25, 65.5, 'A');

    println!("Tuple: Age={}, Weight={}, Grade={}",
        person.0, person.1, person.2);


    // 6. ARRAY
    let numbers: [i32; 5] = [10, 20, 30, 40, 50];

    println!("Array first element: {}", numbers[0]);
    println!("Array second element: {}", numbers[1]);


    // 7. STRING
    let mut name: String = String::from("Rust");
    name.push_str(" Programming");

    println!("String: {}", name);


    // 8. STRING SLICE
    let language: &str = "Rust Language";

    println!("String slice: {}", language);


    // 9. UNIT TYPE
    let empty: () = ();

    println!("Unit type: {:?}", empty);


    // 10. NEVER TYPE
    // Example function is defined below.
    // It never returns normally.


    // 11. OPTION TYPE
    let age: Option<i32> = Some(25);
    let unknown_age: Option<i32> = None;

    println!("Option Some: {:?}", age);
    println!("Option None: {:?}", unknown_age);


    // 12. RESULT TYPE
    let success: Result<i32, &str> = Ok(100);
    let failure: Result<i32, &str> = Err("Something went wrong");

    println!("Result success: {:?}", success);
    println!("Result failure: {:?}", failure);


    // 13. STRUCT
    let student = Student {
        name: String::from("Khan"),
        age: 22,
        marks: 90.5,
    };

    println!("Student: {}, {}, {}",
        student.name, student.age, student.marks);


    // 14. ENUM
    let direction = Direction::North;

    match direction {
        Direction::North => println!("Direction: North"),
        Direction::South => println!("Direction: South"),
        Direction::East => println!("Direction: East"),
        Direction::West => println!("Direction: West"),
    }


    // 15. ARRAY WITH REPEATED VALUES
    let zeros = [0; 5];

    println!("Repeated array: {:?}", zeros);


    // 16. TUPLE DESTRUCTURING
    let (x, y, z) = (10, 20.5, 'B');

    println!("Destructured tuple: {}, {}, {}", x, y, z);
}


// STRUCT DEFINITION
struct Student {
    name: String,
    age: u32,
    marks: f64,
}


// ENUM DEFINITION
enum Direction {
    North,
    South,
    East,
    West,
}


// NEVER TYPE
fn never_returns() -> ! {
    loop {
        // This function never returns.
    }
}
