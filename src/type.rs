/*
Type	Size	Range
i8	8-bit	-128 to 127
i16	16-bit	-32,768 to 32,767
i32	32-bit	Signed 32-bit
i64	64-bit	Signed 64-bit
i128	128-bit	Signed 128-bit
u8	8-bit	0 to 255
u16	16-bit	Unsigned 16-bit
u32	32-bit	Unsigned 32-bit
u64	64-bit	Unsigned 64-bit
u128	128-bit	Unsigned 128-bit
isize	Architecture-dependent	Signed integer
usize	Architecture-dependent	Unsigned integer
}
*/

fn main() {
    let age: i32 = 25;
    let salary: u64 = 50000;
    let number: u8 = 100;

    println!("Age: {}", age);
    println!("Salary: {}", salary);
    println!("Number: {}", number);
}