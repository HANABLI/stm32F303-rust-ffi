use std::ffi;

unsafe extern "C" {
    fn add_numbers(a: ffi::c_int, b: ffi::c_int) -> ffi::c_int;
    fn handle_data(ptr: *const ffi::c_void);
    fn create_buffer() -> *mut ffi::c_void;
    fn free_memory(ptr: *mut ffi::c_void);
    fn get_ascii_string() -> *const ffi::c_char;
    fn print_message(msg: *const ffi::c_char);
    fn print_item(ptr: *const Item);
}

#[repr(C)]
struct Item {
    name: *const ffi::c_char,
    price: f32,
    quantity: u32,
}

fn main() {
    let num = 100;
    let num_ptr = &num as *const i32 as *const ffi::c_void;
    let sum = unsafe { add_numbers(10, 20) };
    println!("Sum = {}", sum);

    let c_buffer : *mut ffi::c_void;
    unsafe {
        handle_data(num_ptr);
        c_buffer = create_buffer();
        if c_buffer.is_null() {
            println!("Failed to create buffer.");
        } else {
            let num_ptr = c_buffer as *mut i32;
            let num = *num_ptr;
            println!("Rust received biffer with value: {}\n", num);
            free_memory(c_buffer);
        }
        
    }

    unsafe {
        let c_str = core::ffi::CStr::from_ptr(get_ascii_string());

        match c_str.to_str() {
            Ok(valid_str) => {
                println!("Valid UTF-8 string: {}\n", valid_str);
            },

            Err(_) => {
                println!("Invalid UTF-8 data");
            }
            
        }
    }
 
    let rust_string = String::from("Hello from Rust");
    let c_string = std::ffi::CString::new(rust_string);
    unsafe {
        match c_string {
            Ok(valid_c_string) =>print_message(valid_c_string.as_ptr()),
        
            Err(_) => print_message(core::ptr::null())
        }
    }
    let item_name = std::ffi::CString::new("wireless mouse").expect("CString failed");

    let item = Item {
        name: item_name.as_ptr(),
        price: 599.99,
        quantity: 2
    };

    unsafe {
        print_item(&item); // *const Item
    }
}
