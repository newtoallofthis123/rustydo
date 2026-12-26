pub mod utils;
pub mod todo;
use sqlite::Connection;

fn main() {
    // println!("RUSTY DO");
    utils::display_title();
    println!("By NoobScience 2023");
    // println!("\n");
    let connection = Connection::open("todo.db").unwrap();
    let db = utils::Db{connection: &connection};
    db.db_init();
    loop {
        let mut choice = String::new();
        println!("^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^");
        println!("add - Add a todo");
        println!("show - Display all todos");
        println!("edit - Rename a todo");
        println!("mark - Mark a todo as completed");
        println!("del - Delete a todo");
        println!("exit - Exit");
        println!("^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^");
        std::io::stdin().read_line(&mut choice).unwrap();
        let choice= choice.trim();
        match choice {
            "add" => {
                let todo = todo::Todo::ask_input();
                db.add_todo(&todo);
            },
            "show" => {
                db.display_all();
            },
            "edit" => {
                println!("Enter the id of the todo to edit:");
                let mut input = String::new();
                let Ok(1..) = std::io::stdin().read_line(&mut input) else {
                    break;
                };
                let Ok(id) = input.trim().parse::<i64>() else {
                    println!("Invalid todo id.");
                    continue;
                };
                println!("Enter the new title:");
                input.clear();
                let Ok(1..) = std::io::stdin().read_line(&mut input) else {
                    break;
                };
                let title = input.trim();
                if title.is_empty() {
                    println!("The title cannot be empty.");
                    continue;
                }
                match db.edit_todo(id, title) {
                    Ok(true) => println!("Todo updated."),
                    Ok(false) => println!("Todo not found."),
                    Err(error) => eprintln!("Could not update todo: {error}"),
                }
            }
            "mark" => {
                println!("Enter the id of the todo to mark as completed:");
                let mut id = String::new();
                std::io::stdin().read_line(&mut id).unwrap();
                let id: i32 = id.trim().parse().unwrap();
                db.mark_complete(id);
            },
            "del" => {
                println!("Enter the id of the todo to delete:");
                let mut id = String::new();
                std::io::stdin().read_line(&mut id).unwrap();
                let id: i32 = id.trim().parse().unwrap();
                db.delete(id);
            },
            "exit" => {
                println!("Thank you for using Rusty Do!");
                break;
            },
            _ => {
                println!("Invalid choice!");
            }
        }
    }
}