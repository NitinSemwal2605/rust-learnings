fn main(){
    let student_name = String::from("Nitin");
    let marks:[u32;5] = [85, 90, 78, 88, 95];

    let mut total:u32 = 0;

    //calculate total marks
    for mark in marks {
        total += mark;
    } 

    let average: u32 = total / marks.len() as u32;

    // Determine grade
    let grade = if average >=90{
        'A'
    } else if average >= 75{
        'B'
    } else if average >= 60{
        'C'
    } else if average >=50{
        'D'
    } else{
        'F'
    };
    
    println!("Student Name : {}",student_name);
    println!("Marks : {:?}",marks);
    println!("Average : {}",average);
    println!("Grade : {}",grade);

}