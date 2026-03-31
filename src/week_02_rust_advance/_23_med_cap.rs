enum TrafficLight {
    Red,
    Green,
    Yellow,
}

fn next_state(light: &TrafficLight) -> TrafficLight {
    match light {
        TrafficLight::Red => TrafficLight::Green,
        TrafficLight::Green => TrafficLight::Yellow,
        TrafficLight::Yellow => TrafficLight::Red,
    }
}

fn name(light: &TrafficLight) -> &str {
    match light {
        TrafficLight::Red => "Red",
        TrafficLight::Green => "Green",
        TrafficLight::Yellow => "Yellow",
    }
}

fn simulate(steps: usize) -> Vec<String> {
    let mut current = TrafficLight::Red;
    let mut result = Vec::new();
    for _ in 0..steps {
        result.push(name(&current).to_string());
        current = next_state(&current);
    }
    result
}
pub fn test_simulate() {
    assert_eq!(simulate(3), ["Red", "Green", "Yellow"]);
}
