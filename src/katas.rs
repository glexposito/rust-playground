use std::collections::{HashMap, HashSet};

pub fn determine_time(durations: Vec<&str>) -> bool {
    let deadline = 86400;
    let mut total_delivery_time = 0;

    for duration in durations {
        let parsed_time: Vec<&str> = duration.split(":").collect();

        let delivery_time = parsed_time[0].parse::<i32>().unwrap() * 3600
            + parsed_time[1].parse::<i32>().unwrap() * 60
            + parsed_time[2].parse::<i32>().unwrap();

        total_delivery_time += delivery_time;

        if total_delivery_time > deadline {
            return false;
        }
    }

    true
}

// https://www.codewars.com/kata/5902bc7aba39542b4a00003d/train/rust
pub fn who_eats_who(zoo: &str) -> Vec<String> {
    let mut animals_diet: HashMap<&str, HashSet<&str>> = HashMap::new();
    animals_diet.insert("antelope", ["grass"].into_iter().collect());
    animals_diet.insert("big-fish", ["little-fish"].into_iter().collect());
    animals_diet.insert("bug", ["leaves"].into_iter().collect());
    animals_diet.insert(
        "bear",
        ["big-fish", "bug", "chicken", "cow", "leaves", "sheep"]
            .into_iter()
            .collect(),
    );
    animals_diet.insert("chicken", ["bug"].into_iter().collect());
    animals_diet.insert("cow", ["grass"].into_iter().collect());
    animals_diet.insert("fox", ["chicken", "sheep"].into_iter().collect());
    animals_diet.insert("giraffe", ["leaves"].into_iter().collect());
    animals_diet.insert("lion", ["antelope", "cow"].into_iter().collect());
    animals_diet.insert("panda", ["leaves"].into_iter().collect());
    animals_diet.insert("sheep", ["grass"].into_iter().collect());

    let mut alive_animals: Vec<&str> = zoo.split(',').filter(|s| !s.is_empty()).collect();
    let mut disaster_timeline: Vec<String> = vec![alive_animals.join(",")];

    loop {
        let mut eaten_animal_index: Option<usize> = None;
        let mut predator: Option<&str> = None;

        for (i, animal) in alive_animals.iter().enumerate() {
            if let Some(diet) = animals_diet.get(animal) {
                if i > 0 && diet.contains(alive_animals[i - 1]) {
                    eaten_animal_index = Some(i - 1);
                } else if i + 1 < alive_animals.len() && diet.contains(alive_animals[i + 1]) {
                    eaten_animal_index = Some(i + 1);
                }

                if eaten_animal_index.is_some() {
                    predator = Some(animal);
                    break;
                }
            }
        }

        match eaten_animal_index {
            Some(idx) => {
                if let Some(predator) = predator {
                    disaster_timeline.push(format!("{} eats {}", predator, alive_animals[idx]));
                }
                alive_animals.remove(idx);
            }
            None => break,
        }
    }

    disaster_timeline.push(alive_animals.join(","));

    disaster_timeline
}
