use std::fs;

struct Parser {
    prefix: String,
    num1: String,
    num2: String,
    res_n1: Option<i32>,
    res_n2: Option<i32>,
}

impl Parser {
    fn new() -> Self {
        Self {
            prefix: String::new(),
            num1: String::new(),
            num2: String::new(),
            res_n1: None,
            res_n2: None,
        }
    }

    fn reset(&mut self) {
        *self = Parser::new();
    }

    fn consume(&mut self, c: char) -> bool {
        let prefix = String::from("mul(");
        if self.prefix != prefix {
            self.prefix.push(c);
            if !prefix.starts_with(&self.prefix) {
                return false;
            }

            return true;
        }

        if self.res_n1 == None {
            if c == ',' {
                let res = self.num1.parse();
                if res.is_err() {
                    return false;
                }

                self.res_n1 = Some(res.unwrap());
                return true;
            }

            if self.num1.len() >= 3 {
                return false;
            }

            if !c.is_ascii_digit() {
                return false;
            }

            self.num1.push(c);
            return true;
        }

        if self.res_n2 == None {
            if c == ')' {
                let res = self.num2.parse();
                if res.is_err() {
                    return false;
                }

                self.res_n2 = Some(res.unwrap());
                return true;
            }

            if self.num2.len() >= 3 {
                return false;
            }

            if !c.is_ascii_digit() {
                return false;
            }

            self.num2.push(c);
            return true;
        }

        false
    }

    fn result(&self) -> Option<i32> {
        if self.res_n1.is_some() && self.res_n2.is_some() {
            let n1 = self.res_n1.unwrap();
            let n2 = self.res_n2.unwrap();
            return Some(n1 * n2);
        }

        None
    }
}

fn v1() {
    let data = fs::read_to_string("year2024/day03/data.txt").unwrap();
    let data: String = data.lines().collect();

    let mut char_iter = data.chars().peekable();
    let mut sum = 0;
    let mut parser = Parser::new();
    while let Some(c) = char_iter.peek() {
        if !parser.consume(*c) {
            parser.reset();
        }

        if let Some(res) = parser.result() {
            sum += res;
            parser.reset();
        }

        char_iter.next();
    }

    println!("Result: {sum}");
}

struct ParserV2 {
    current: String,
    enabled: bool,
    state: ParserState,
    res_n1: Option<i32>,
    res_n2: Option<i32>,
}

enum ParserState {
    Prefix,
    Num1,
    Num2,
}

impl ParserV2 {
    fn new() -> Self {
        Self {
            current: String::new(),
            enabled: true,
            state: ParserState::Prefix,
            res_n1: None,
            res_n2: None,
        }
    }

    fn reset(&mut self) {
        self.current = String::new();
        self.state = ParserState::Prefix;
        self.res_n1 = None;
        self.res_n2 = None;
    }

    fn consume(&mut self, c: char) -> bool {
        self.current.push(c);

        if self.enabled {
            self.check_enabled()
        } else {
            self.check_disabled()
        }
    }

    fn check_enabled(&mut self) -> bool {
        match self.state {
            ParserState::Prefix => {
                let mul = String::from("mul(");
                let dont = String::from("don't()");
                if self.current == dont {
                    self.enabled = false;
                    return false;
                }

                if self.current == mul {
                    self.state = ParserState::Num1;
                    self.current = String::new();
                    return true;
                }

                if mul.starts_with(&self.current) || dont.starts_with(&self.current) {
                    return true;
                }

                return false;
            }

            ParserState::Num1 => {
                if self.current.ends_with(",") {
                    let mut num = self.current.clone();
                    num.pop();
                    let res = num.parse();
                    if res.is_err() {
                        return false;
                    }

                    self.res_n1 = Some(res.unwrap());
                    self.state = ParserState::Num2;
                    self.current = String::new();
                    return true;
                }

                if self.current.len() >= 3 {
                    return false;
                }

                if self.current.parse::<i32>().is_err() {
                    return false;
                }

                return true;
            }

            ParserState::Num2 => {
                if self.current.ends_with(")") {
                    let mut num = self.current.clone();
                    num.pop();
                    let res = num.parse();
                    if res.is_err() {
                        return false;
                    }

                    self.res_n2 = Some(res.unwrap());
                    return true;
                }

                if self.current.len() >= 3 {
                    return false;
                }

                if self.current.parse::<i32>().is_err() {
                    return false;
                }

                return true;
            }
        };
    }

    fn check_disabled(&mut self) -> bool {
        let prefix = String::from("do()");
        if self.current == prefix {
            self.enabled = true;
            return false;
        }

        if prefix.starts_with(&self.current) {
            return true;
        }

        false
    }

    fn result(&self) -> Option<i32> {
        if self.res_n1.is_some() && self.res_n2.is_some() {
            let n1 = self.res_n1.unwrap();
            let n2 = self.res_n2.unwrap();
            return Some(n1 * n2);
        }

        None
    }
}

fn v2() {
    let data = fs::read_to_string("year2024/day03/data.txt").unwrap();
    let data: String = data.lines().collect();

    let mut char_iter = data.chars().peekable();
    let mut sum = 0;
    let mut parser = ParserV2::new();
    while let Some(c) = char_iter.peek() {
        if !parser.consume(*c) {
            parser.reset();
        }

        if let Some(res) = parser.result() {
            sum += res;
            parser.reset();
        }

        char_iter.next();
    }

    println!("Result: {sum}");
}

fn main() {
    v1();
    v2();
}
