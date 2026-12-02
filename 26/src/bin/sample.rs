fn main() {


    let input = include_str!("../../inputs/day01.txt");
    let data = parse(input);
}

fn parse(input: &str) -> Vec<u64>
{
    todo!()    
}

fn part1(data: &[u64]) -> u64
{
    todo!()
}

fn part2(data: &[u64]) -> u64
{
    todo!()
}

#[cfg(test)]
mod tests 
{
    use super::*;

    const SAMPLE: &str = include_str!("../../inputs/day01_sample.txt");
    
    #[test]
    fn test_part1()
    {
        let data = parse(SAMPLE);
        assert_eq!(part1(&data), 0); //Replace 0 with the puzzles sample answer
    }
}