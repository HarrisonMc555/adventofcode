use num_derive::{Num, NumOps, One, Unsigned, Zero};

use crate::{
    days::{Day, Debug, Example, Part},
    debug_println,
};

const DEBUG: bool = true;

pub struct Day10;

impl Day for Day10 {
    fn number(&self) -> u32 {
        10
    }

    fn part1(&self, example: Example, _debug: Debug) -> String {
        let lines = self.get_lines(Part::Part1, example);
        let machine_defs = lines
            .into_iter()
            .map(|line| MachineDef::parse(&line))
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        let steps_per_machine = machine_defs
            .into_iter()
            .inspect(|machine_def| {
                debug_println!(
                    DEBUG,
                    "Finding steps for machine definition {machine_def:?}"
                )
            })
            .map(|machine_def| machine_def.find_num_button_presses_naive())
            .inspect(|result| debug_println!(DEBUG, "Found solution: {result:?}"))
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        let answer = steps_per_machine
            .into_iter()
            .map(|steps| steps.into_iter().sum::<usize>())
            .sum::<usize>();
        answer.to_string()
    }

    fn part2(&self, example: Example, _debug: Debug) -> String {
        let lines = self.get_lines(Part::Part1, example);
        let machine_defs = lines
            .into_iter()
            .map(|line| MachineDef::parse(&line))
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        let steps_per_machine = machine_defs
            .into_iter()
            .inspect(|machine_def| {
                debug_println!(
                    DEBUG,
                    "Finding steps for machine definition {machine_def:?}"
                )
            })
            .enumerate()
            .inspect(|(index, _)| debug_println!(DEBUG, "##### Machine Definition {index} #####"))
            .map(|(_, machine_def)| machine_def)
            .map(|machine_def| machine_def.find_num_button_presses_part2())
            .inspect(|result| {
                debug_println!(
                    DEBUG,
                    "Found solution with {} steps",
                    result
                        .as_ref()
                        .map(|steps| steps.len().to_string())
                        .unwrap_or_else(|_| "(error)".to_string())
                )
            })
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        let answer = steps_per_machine
            .into_iter()
            .map(|steps| steps.into_iter().sum::<usize>())
            .sum::<usize>();
        answer.to_string()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct MachineDef {
    indicator_light_diagram: Vec<IndicatorLight>,
    button_wiring_schematics: Vec<ButtonWiringSchematic>,
    joltage_requirements: Vec<Joltage>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum IndicatorLight {
    Off,
    On,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct ButtonWiringSchematic {
    indices: Vec<usize>,
}

#[derive(
    Zero, One, NumOps, Num, Unsigned, Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash,
)]
struct Joltage(usize);

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum SolutionState {
    Impossible,
    Solution(Vec<usize>),
}

impl MachineDef {
    pub fn num_buttons(&self) -> usize {
        self.button_wiring_schematics.len()
    }

    pub fn num_joltages(&self) -> usize {
        self.joltage_requirements.len()
    }

    pub fn find_num_button_presses(&self) -> Result<Vec<usize>, String> {
        if self
            .indicator_light_diagram
            .iter()
            .all(|light| *light == IndicatorLight::Off)
        {
            return Ok(Vec::new());
        }

        let mut light_to_button = self
            .indicator_light_diagram
            .iter()
            .map(|_| vec![false; self.num_buttons()])
            .collect::<Vec<_>>();
        for (button_index, button_wiring_schematic) in
            self.button_wiring_schematics.iter().enumerate()
        {
            for index in button_wiring_schematic.indices.iter() {
                let Some(button_indices) = light_to_button.get_mut(*index) else {
                    return Err(format!(
                        "Index {index:?} in button wiring schematic {button_wiring_schematic:?} is out of range"
                    ));
                };
                button_indices[button_index] = true;
            }
        }

        todo!()
        // self.find_num_button_presses_recursive(&light_to_button, &[], 0)
        //     .and_then(|solution_state| match solution_state {
        //         SolutionState::Impossible => {
        //             Err(format!("Impossible machine definition: {self:?}"))
        //         }
        //         SolutionState::Solution(steps) => Ok(steps),
        //     })
    }

    pub fn find_num_button_presses_naive(&self) -> Result<Vec<usize>, String> {
        if self
            .indicator_light_diagram
            .iter()
            .all(|light| *light == IndicatorLight::Off)
        {
            return Ok(Vec::new());
        }
        let num_buttons = self.num_buttons();
        let buttons_on_iter = self
            .indicator_light_diagram
            .iter()
            .map(|indicator_light| *indicator_light == IndicatorLight::On);
        let target_lights_on_bitmask = booleans_to_bitmask(buttons_on_iter);
        for num_buttons_pressed in 1..=num_buttons {
            for buttons_on_bitmask in self.get_buttons_on_bitmasks(num_buttons_pressed) {
                let lights_on_bitmask =
                    self.buttons_bitmask_to_lights_on_bitmask(buttons_on_bitmask)?;
                if lights_on_bitmask == target_lights_on_bitmask {
                    return Ok(bitmask_to_bool_iter(num_buttons, buttons_on_bitmask)
                        .map(|b| if b { 1 } else { 0 })
                        .collect());
                }
            }
        }
        Err(format!(
            "Impossible final state {:?} with button wiring schematics {:?}",
            self.indicator_light_diagram, self.button_wiring_schematics
        ))
    }

    fn find_num_button_presses_part2(&self) -> Result<Vec<usize>, String> {
        let button_indices = {
            // Order button indices from most joltage added to least joltage
            // added. Every time a button is pressed, it adds one joltage per
            // counter it affects. If we try to add the most joltages as
            // possible and work from there, we will find the minimum number of
            // button presses when we find any solution.
            let mut button_indices = (0..self.num_buttons()).collect::<Vec<_>>();
            button_indices.sort_unstable_by_key(|button_index| {
                -(self.button_wiring_schematics[*button_index].indices.len() as isize)
            });
            button_indices
        };
        let mut cur_joltages = vec![Joltage(0); self.num_joltages()];
        let mut button_counts = vec![0; self.num_buttons()];
        debug_println!(DEBUG, "Trying to find solution");
        debug_println!(DEBUG, "Target joltages:");
        for (joltage_index, req) in self.joltage_requirements.iter().enumerate() {
            debug_println!(DEBUG, "  Joltage #{joltage_index}: {}", req.0);
        }
        debug_println!(DEBUG, "Buttons schematics:");
        for (button_index, schematic) in self.button_wiring_schematics.iter().enumerate() {
            debug_println!(
                DEBUG,
                "  Button #{button_index}: {:?}",
                schematic.indices.to_vec()
            );
        }
        debug_println!(DEBUG);
        self.find_num_button_presses_part2_try2_recursive(
            &button_indices,
            &mut cur_joltages,
            &mut button_counts,
        )
    }

    fn find_num_button_presses_part2_try2_recursive(
        &self,
        button_indices: &[usize],
        cur_joltages: &mut [Joltage],
        button_counts: &mut [usize],
    ) -> Result<Vec<usize>, String> {
        // This totally works, but is unusably slow for the actual problem.
        if cur_joltages
            .iter()
            .zip(self.joltage_requirements.iter())
            .all(|(joltage1, joltage2)| joltage1 == joltage2)
        {
            debug_println!(DEBUG, "FOUND SOLUTION: {button_counts:?}");
            return Ok(button_counts.to_vec());
        }
        {
            let indentation = "  ".repeat(self.num_buttons() - button_indices.len());
            debug_println!(DEBUG, "{indentation}Recurse with:");
            debug_println!(DEBUG, "{indentation}Button indices: {button_indices:?}");
            debug_println!(DEBUG, "{indentation}Current joltages: {cur_joltages:?}");
            debug_println!(DEBUG, "{indentation}Button counts: {button_counts:?}");
        }
        let Some((button_index, button_indices)) = button_indices.split_first() else {
            if self
                .joltage_requirements
                .iter()
                .zip(cur_joltages.iter())
                .all(|(joltage1, joltage2)| joltage1 == joltage2)
            {
                return Ok(button_counts.to_vec());
            } else {
                return Err(format!(
                    "No more button indices with button counts: {button_counts:?}"
                ));
            }
        };
        {
            let indentation = "  ".repeat(self.num_buttons() - button_indices.len() - 1);
            debug_println!(DEBUG, "{indentation}Current button index: {button_index}");
        }
        let schematic = self
            .button_wiring_schematics
            .get(*button_index)
            .ok_or_else(|| format!("Invalid button index {button_index}"))?;

        let mut num_presses_iter = schematic.indices.iter().map(|&index| {
            let target_joltage = self
                .joltage_requirements
                .get(index)
                .ok_or_else(|| format!("Invalid joltage index {index}"))?;
            let cur_joltage = cur_joltages
                .get(index)
                .ok_or_else(|| format!("Invalid joltage index {index}"))?;
            {
                let indentation = "  ".repeat(self.num_buttons() - button_indices.len() - 1) + " ";
                debug_println!(DEBUG, "{indentation}Joltage #{index} has target joltage {target_joltage:?} and current joltage {cur_joltage:?}");
            }
            if cur_joltage > target_joltage {
                return Err(format!("Already too many presses for joltage index {index}"));
            }
            let num_presses_needed = target_joltage.0 - cur_joltage.0;
            {
                let indentation = "  ".repeat(self.num_buttons() - button_indices.len() - 1) + " ";
                debug_println!(DEBUG, "{indentation}(needs {num_presses_needed} presses)");
            }
            Ok::<_, String>(num_presses_needed)
        });

        let max_num_presses = num_presses_iter
            .try_fold(None, |cur_min: Option<usize>, num_presses| {
                let num_presses = num_presses?;
                let next_min = match cur_min {
                    Some(cur_min) => cur_min.min(num_presses),
                    None => num_presses,
                };
                Ok::<_, String>(Some(next_min))
            })?
            .ok_or_else(|| "Nothing needs pressing?".to_string())?;

        for num_presses in (0..=max_num_presses).rev() {
            {
                let indentation = "  ".repeat(self.num_buttons() - button_indices.len() - 1) + " ";
                debug_println!(DEBUG, "{indentation}Trying with {num_presses} presses:");
            }
            for &joltage_index in schematic.indices.iter() {
                let cur_joltage = cur_joltages
                    .get_mut(joltage_index)
                    .ok_or_else(|| format!("Invalid joltage index {joltage_index}"))?;
                *cur_joltage = *cur_joltage + Joltage(num_presses);
            }
            let button_count = button_counts
                .get_mut(*button_index)
                .ok_or_else(|| format!("Invalid button index {button_index}"))?;
            *button_count = num_presses;
            match self.find_num_button_presses_part2_try2_recursive(
                button_indices,
                cur_joltages,
                button_counts,
            ) {
                Ok(solution) => return Ok(solution),
                Err(reason) => {
                    let indentation =
                        "  ".repeat(self.num_buttons() - button_indices.len() - 1) + " ";
                    debug_println!(
                        DEBUG,
                        "{indentation}Failed with {num_presses} presses: {reason}"
                    );
                }
            };
            for &joltage_index in schematic.indices.iter() {
                let cur_joltage = cur_joltages
                    .get_mut(joltage_index)
                    .ok_or_else(|| format!("Invalid joltage index {joltage_index}"))?;
                *cur_joltage = *cur_joltage - Joltage(num_presses);
            }
        }

        Err(format!(
            "Impossible with provided button counts: {button_counts:?} and current joltages: {cur_joltages:?}"
        ))
    }

    fn get_buttons_on_bitmasks(&self, num_buttons_pressed: usize) -> impl Iterator<Item = u64> {
        get_nums_with_bits_set(self.num_buttons(), num_buttons_pressed)
    }

    fn buttons_bitmask_to_lights_on_bitmask(&self, buttons_on_bitmask: u64) -> Result<u64, String> {
        let mut lights_on_bitmask = 0;
        for button_index in bitmask_to_indices_iter(buttons_on_bitmask) {
            lights_on_bitmask = self.toggle_button_bitmask(lights_on_bitmask, button_index)?;
        }
        Ok(lights_on_bitmask)
    }

    fn toggle_button(
        &self,
        state: &[IndicatorLight],
        schematic: &ButtonWiringSchematic,
    ) -> Result<Vec<IndicatorLight>, String> {
        let mut state = state.to_vec();
        for &index in schematic.indices.iter() {
            let Some(light) = state.get_mut(index) else {
                return Err(format!("Button index {index} out of range {}", state.len()));
            };
            light.toggle();
        }
        Ok(state)
    }

    fn toggle_button_bitmask(
        &self,
        mut lights_on_bitmask: u64,
        button_index: usize,
    ) -> Result<u64, String> {
        let schematic = self
            .button_wiring_schematics
            .get(button_index)
            .ok_or_else(|| format!("Invalid button index {button_index}"))?;
        for &index in schematic.indices.iter() {
            let light_mask = 1 << index;
            lights_on_bitmask ^= light_mask;
        }
        Ok(lights_on_bitmask)
    }

    pub fn parse(string: &str) -> Result<Self, String> {
        let pieces = string.split(" ").collect::<Vec<_>>();
        let num_pieces = pieces.len();
        if num_pieces < 3 {
            return Err(format!("Invalid machine definition: \"{string}\""));
        }
        let indicator_light_diagram = pieces[0];
        let button_wiring_schematics = &pieces[1..num_pieces - 1];
        let joltage_requirements = pieces[num_pieces - 1];
        let indicator_light_diagram = IndicatorLight::parse_all(indicator_light_diagram)?;
        let button_wiring_schematics = ButtonWiringSchematic::parse_all(button_wiring_schematics)?;
        let joltage_requirements = Joltage::parse_all(joltage_requirements)?;
        if indicator_light_diagram.len() != joltage_requirements.len() {
            return Err(format!(
                "Machine definition contains {} indicator lights but {} joltage requirements",
                indicator_light_diagram.len(),
                joltage_requirements.len()
            ));
        }
        Ok(Self {
            indicator_light_diagram,
            button_wiring_schematics,
            joltage_requirements,
        })
    }
}

fn bitmask_to_indices_vec(mut bitmask: u64) -> Vec<usize> {
    let mut indices = Vec::new();
    if bitmask == 0 {
        return indices;
    }
    for index in 0..u64::BITS {
        let index_mask = 1 << index;
        if bitmask & index_mask != 0 {
            indices.push(index as usize);
            bitmask &= !index_mask;
            if bitmask == 0 {
                return indices;
            }
        }
    }
    unreachable!()
}

fn bitmask_to_bool_iter(num_bits: usize, bitmask: u64) -> impl Iterator<Item = bool> {
    (0..num_bits).map(move |index| {
        let index_mask = 1 << index;
        bitmask & index_mask != 0
    })
}

fn bitmask_to_indices_iter(bitmask: u64) -> impl Iterator<Item = usize> {
    struct Iter {
        bitmask: u64,
        index: u32,
    }
    impl Iterator for Iter {
        type Item = usize;
        fn next(&mut self) -> Option<Self::Item> {
            if self.bitmask == 0 {
                return None;
            }
            for index in self.index..u64::BITS {
                self.index = index;
                let index_mask = 1 << index;
                if self.bitmask & index_mask == 0 {
                    continue;
                }
                self.bitmask &= !index_mask;
                return Some(index as usize);
            }
            None
        }
    }
    Iter { bitmask, index: 0 }
}

fn indices_to_bitmask(indices: &[usize]) -> u64 {
    let mut bitmask = 0;
    for index in indices {
        let index_mask = 1 << index;
        bitmask |= index_mask;
    }
    bitmask
}

fn booleans_to_bitmask<T>(booleans: T) -> u64
where
    T: IntoIterator<Item = bool>,
{
    let mut bitmask = 0;
    for (index, b) in booleans.into_iter().enumerate() {
        if b {
            let index_mask = 1 << index;
            bitmask |= index_mask;
        }
    }
    bitmask
}

fn get_nums_with_bits_set(num_bits: usize, num_bits_set: usize) -> impl Iterator<Item = u64> {
    // There are more efficient algorithms to generate a sequence of
    // integers with exactly N set bits. I'm not using them right now.
    let max_bitmask = 1 << num_bits;
    (0..max_bitmask).filter(move |bitmask: &u64| bitmask.count_ones() == num_bits_set as u32)
}

fn result_max<T: Ord, E, I>(iterator: I) -> Result<Option<T>, E>
where
    I: IntoIterator<Item = Result<T, E>>,
{
    let mut max_value_holder: Option<T> = None;
    for result in iterator.into_iter() {
        match result {
            Ok(value) => {
                max_value_holder = Some(match max_value_holder {
                    Some(max_value) => max_value.max(value),
                    None => value,
                })
            }
            Err(e) => {
                return Err(e);
            }
        }
    }
    Ok(max_value_holder)
}

impl IndicatorLight {
    pub fn toggle(&mut self) {
        *self = match self {
            IndicatorLight::Off => IndicatorLight::On,
            IndicatorLight::On => IndicatorLight::Off,
        }
    }

    pub fn toggled(self) -> Self {
        match self {
            IndicatorLight::Off => IndicatorLight::On,
            IndicatorLight::On => IndicatorLight::Off,
        }
    }

    pub fn parse_all(string: &str) -> Result<Vec<Self>, String> {
        let chars = string.chars().collect::<Vec<_>>();
        let num_chars = chars.len();
        if num_chars < 2 || chars[0] != '[' || chars[num_chars - 1] != ']' {
            return Err(format!("Invalid indicator lights: {string}"));
        }
        let indicator_lights = chars[1..num_chars - 1]
            .iter()
            .copied()
            .map(IndicatorLight::from_char)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(indicator_lights)
    }

    pub fn from_char(c: char) -> Result<Self, String> {
        Ok(match c {
            '.' => Self::Off,
            '#' => Self::On,
            _ => return Err(format!("Invalid indicator light: {c}")),
        })
    }
}

impl ButtonWiringSchematic {
    pub fn parse_all(strings: &[&str]) -> Result<Vec<Self>, String> {
        strings
            .iter()
            .copied()
            .map(ButtonWiringSchematic::parse)
            .collect()
    }

    pub fn parse(string: &str) -> Result<Self, String> {
        let chars = string.chars().collect::<Vec<_>>();
        let num_chars = chars.len();
        if num_chars < 2 || chars[0] != '(' || chars[num_chars - 1] != ')' {
            return Err(format!("Invalid button wiring schematic: {string}"));
        }
        let inside = chars[1..num_chars - 1].iter().collect::<String>();
        let button_strings = inside.split(",");
        let buttons = button_strings
            .into_iter()
            .map(parse_index)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self { indices: buttons })
    }
}

pub fn parse_index(string: &str) -> Result<usize, String> {
    let index = string.parse::<usize>().map_err(|e| e.to_string())?;
    Ok(index)
}

impl Joltage {
    pub fn parse_all(string: &str) -> Result<Vec<Self>, String> {
        let chars = string.chars().collect::<Vec<_>>();
        let num_chars = chars.len();
        if num_chars < 2 || chars[0] != '{' || chars[num_chars - 1] != '}' {
            return Err(format!("Invalid joltage requirement: {string}"));
        }
        let inside = chars[1..num_chars - 1].iter().collect::<String>();
        let button_strings = inside.split(",");
        let joltage_requirements = button_strings
            .into_iter()
            .map(Joltage::parse)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(joltage_requirements)
    }

    pub fn parse(string: &str) -> Result<Self, String> {
        let joltage = string.parse::<usize>().map_err(|e| e.to_string())?;
        Ok(Self(joltage))
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_examples_part1() {
        assert_eq!("7", Day10.part1(Example::Example, Debug::NotDebug));
    }

    #[test]
    fn test_real_part1() {
        assert_eq!("444", Day10.part1(Example::Real, Debug::NotDebug));
    }

    #[test]
    fn test_examples_part2() {
        assert_eq!("33", Day10.part2(Example::Example, Debug::NotDebug));
    }

    #[test]
    #[ignore]
    fn test_real_part2() {
        assert_eq!("0", Day10.part2(Example::Real, Debug::NotDebug));
    }

    #[test]
    fn test_indices_to_bitmask() {
        assert_eq!(0, indices_to_bitmask(&[]));
        assert_eq!(1, indices_to_bitmask(&[0]));
        assert_eq!(2, indices_to_bitmask(&[1]));
        assert_eq!(3, indices_to_bitmask(&[0, 1]));
        assert_eq!(3, indices_to_bitmask(&[1, 0]));
        assert_eq!(4, indices_to_bitmask(&[2]));
        assert_eq!(5, indices_to_bitmask(&[0, 2]));
        assert_eq!(5, indices_to_bitmask(&[2, 0]));
    }

    #[test]
    fn test_bitmask_to_indices() {
        assert_eq!(Vec::<usize>::new(), bitmask_to_indices_vec(0));
        assert_eq!(vec![0], bitmask_to_indices_vec(1));
        assert_eq!(vec![1], bitmask_to_indices_vec(2));
        assert_eq!(vec![0, 1], bitmask_to_indices_vec(3));
        assert_eq!(vec![2], bitmask_to_indices_vec(4));
        assert_eq!(vec![0, 2], bitmask_to_indices_vec(5));
        assert_eq!(vec![1, 2], bitmask_to_indices_vec(6));
        assert_eq!(vec![0, 1, 2], bitmask_to_indices_vec(7));
        assert_eq!(vec![3], bitmask_to_indices_vec(8));
    }

    #[test]
    fn test_get_nums_with_bits_set() {
        let get_nums_with_bits_set = |num_bits, num_bits_set| {
            get_nums_with_bits_set(num_bits, num_bits_set).collect::<Vec<_>>()
        };
        assert_eq!(vec![1], get_nums_with_bits_set(1, 1));
        assert_eq!(vec![1, 2], get_nums_with_bits_set(2, 1));
        assert_eq!(vec![3], get_nums_with_bits_set(2, 2));
        assert_eq!(vec![1, 2, 4], get_nums_with_bits_set(3, 1));
        assert_eq!(vec![3, 5, 6], get_nums_with_bits_set(3, 2));
        assert_eq!(vec![1, 2, 4, 8], get_nums_with_bits_set(4, 1));
        assert_eq!(vec![3, 5, 6, 9, 10, 12], get_nums_with_bits_set(4, 2));

        for num_bits in 1..=4 {
            let max_value = 1 << num_bits;
            for num_bits_set in 0..=num_bits {
                assert!(
                    super::get_nums_with_bits_set(num_bits, num_bits_set)
                        .all(|num| num.count_ones() == num_bits_set as u32 && num < max_value)
                );
            }
        }
    }

    #[test]
    fn test_bitmask_to_bool_iter() {
        let bitmask_to_bool_iter =
            |num_bits, bitmask| bitmask_to_bool_iter(num_bits, bitmask).collect::<Vec<_>>();
        assert_eq!(vec![false], bitmask_to_bool_iter(1, 0));
        assert_eq!(vec![true], bitmask_to_bool_iter(1, 1));
        assert_eq!(vec![false, false], bitmask_to_bool_iter(2, 0));
        assert_eq!(vec![true, false], bitmask_to_bool_iter(2, 1));
        assert_eq!(vec![false, true], bitmask_to_bool_iter(2, 2));
        assert_eq!(vec![true, true], bitmask_to_bool_iter(2, 3));
    }
}
