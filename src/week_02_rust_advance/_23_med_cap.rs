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
    let mut pres = TrafficLight::Red;
    let mut r = Vec::new();
    r.push(name(&pres).to_string());
    for _ in 0..steps {
        pres = next_state(&pres);
        r.push(name(&pres).to_string());
    }
    r
}
pub fn test_simulate() {
    assert_eq!(simulate(0), ["Red"]);
}
