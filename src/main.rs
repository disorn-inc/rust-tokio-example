use tokio;

async fn gather_herb() {
    println!("Gathering herbs...");
}

async fn collect_gold() {
    println!("Collecting gold...");
}

async fn fight_monster() {
    println!("Fighting monster...");
}

#[tokio::main]
async fn main() {
    let task1 = tokio::spawn(gather_herb());
    let task2 = tokio::spawn(collect_gold());
    let task3 = tokio::spawn(fight_monster());

    let _ = tokio::join!(task1, task2, task3);
}
