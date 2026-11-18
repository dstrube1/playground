/*
https://www.youtube.com/watch?v=0y6RKiIk6cs
around 9:40

Exploring:
1- ownership model
2- borrowing mechanics

//to run:
//cargo run

*/


fn main() {
		
	ownership_test_1();
	ownership_test_2();
}

fn ownership_test_1(){
	let b = 1;
	let c = b;
	ownership_test_1a(c);
	// c gave ownership of variable containing 1 to a ownership_test_1, 
	// after which a was deleted (use of moved value); so the following should fail:
	ownership_test_1a(c);
	//but it didn't; so maybe I'm misunderstanding what's being said at the 3:30 mark here:
	// https://www.youtube.com/watch?v=0y6RKiIk6cs
	
}
fn ownership_test_1a(a: i32){
	println!("a: {}",a);
}

// Trying again, this time from an example from about 2:49 here:
// https://www.youtube.com/watch?v=R-tLX37Xgx8
fn ownership_test_2(){
	let prompt = String::from("hello");
	let owner = prompt;
	println!("owner: {}", owner);
	//println!("prompt: {}", prompt);
	// There it is:
	// error[E0382]: borrow of moved value: `prompt`
	// value borrowed here after move
}
/*
pub enum Option<T>{
	None,
	Some(T),
}

pub struct UserProfile{
	display_name: String,
}
impl UserProfile{
	pub fn new(name: String) -> Self{
		// In Rust, you can omit the return keyword. 
		// Just write the value on the last line of the function, without a semicolon:
		UserProfile{name}
	}
	pub fn get_display_name() -> String{
		display_name
	}
}

pub struct User{
	name: Option<String>,
}
impl User{
	pub fn new(mut name: String) -> Self{
		// In Rust, you can omit the return keyword. 
		// Just write the value on the last line of the function, without a semicolon:
		User{name}
	}
	
	pub fn rename(&mut self, mut new_name: String){
		self.name = new_name;
	}
	
	pub fn from_user_profile(profile: &mut UserProfile) -> Result<Self, String>{
		let display_name = profile.get_display_name();
		match display_name{
			Some(name) => Ok(User::new(display_name)),
			None => Err("No display name found".to_string()),
		}
	}
}
*/