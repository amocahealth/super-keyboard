//! Offline mathematical functions used by the calculator panel.

#[derive(Debug, Clone, PartialEq)]
enum Expr {
    Number(f64),
    Variable(String),
    Unary(char, Box<Self>),
    Binary(char, Box<Self>, Box<Self>),
    Factorial(Box<Self>),
    Call(String, Vec<Self>),
}

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Number(f64),
    Name(String),
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Caret,
    Bang,
    SquareRoot,
    LeftParen,
    RightParen,
    Comma,
    End,
}

pub fn evaluate(source: &str) -> Result<f64, String> {
    let expression = parse(source)?;
    let result = evaluate_expr(&expression)?;
    finite(result)
}

pub fn simplify(source: &str) -> Result<String, String> {
    let expression = simplify_expr(parse(source)?);
    Ok(format_expr(&expression))
}

pub fn differentiate(source: &str, variable: &str) -> Result<String, String> {
    let variable = normalize_variable(variable)?;
    let expression = parse(source)?;
    Ok(format_expr(&simplify_expr(derivative(
        &expression,
        &variable,
    )?)))
}

pub fn solve_real(source: &str, variable: &str) -> Result<Vec<f64>, String> {
    let variable = normalize_variable(variable)?;
    let (left, right) = source.split_once('=').ok_or_else(|| {
        "Enter an equation with one equals sign, such as x^2 - 5x + 6 = 0.".to_owned()
    })?;
    if right.contains('=') {
        return Err("An equation must contain only one equals sign.".into());
    }
    let equation = Expr::Binary('-', Box::new(parse(left)?), Box::new(parse(right)?));
    let [constant, linear, quadratic] = polynomial(&equation, &variable)?;
    if quadratic == 0.0 {
        if linear == 0.0 {
            return if constant.abs() < f64::EPSILON {
                Err("Every value satisfies this equation.".into())
            } else {
                Ok(Vec::new())
            };
        }
        return Ok(vec![finite(-constant / linear)?]);
    }
    let discriminant = linear * linear - 4.0 * quadratic * constant;
    if discriminant < 0.0 {
        return Ok(Vec::new());
    }
    let root = discriminant.sqrt();
    let mut roots = vec![
        finite((-linear - root) / (2.0 * quadratic))?,
        finite((-linear + root) / (2.0 * quadratic))?,
    ];
    roots.sort_by(f64::total_cmp);
    roots.dedup_by(|a, b| *a == *b);
    Ok(roots)
}

fn normalize_variable(variable: &str) -> Result<String, String> {
    let mut chars = variable.chars();
    let valid_first = chars
        .next()
        .is_some_and(|ch| ch.is_alphabetic() || ch == '_');
    if !valid_first || !chars.all(|ch| ch.is_alphanumeric() || ch == '_') {
        return Err("Use a simple variable name such as x.".into());
    }
    Ok(variable.to_lowercase())
}

#[derive(Debug, Clone, PartialEq)]
pub struct Statistics {
    pub count: usize,
    pub minimum: f64,
    pub maximum: f64,
    pub mean: f64,
    pub median: f64,
    pub range: f64,
    pub population_variance: f64,
    pub population_standard_deviation: f64,
    pub sample_variance: Option<f64>,
    pub sample_standard_deviation: Option<f64>,
    pub q1: f64,
    pub q3: f64,
    pub modes: Vec<f64>,
}

pub fn statistics(values: &[f64]) -> Result<Statistics, String> {
    if values.is_empty() {
        return Err("Enter at least one number, separated by commas.".into());
    }
    if values.iter().any(|value| !value.is_finite()) {
        return Err("Statistics require finite numbers.".into());
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let count = sorted.len();
    let mean = sorted.iter().map(|value| value / count as f64).sum::<f64>();
    let population_variance = sorted
        .iter()
        .map(|value| (value - mean).powi(2))
        .sum::<f64>()
        / count as f64;
    if !mean.is_finite() || !population_variance.is_finite() {
        return Err("The requested statistics exceed the finite-number range.".into());
    }
    let mut modes = Vec::new();
    let mut max_frequency = 1;
    let mut index = 0;
    while index < count {
        let mut end = index + 1;
        while end < count && sorted[end] == sorted[index] {
            end += 1;
        }
        let frequency = end - index;
        if frequency > max_frequency {
            max_frequency = frequency;
            modes.clear();
            modes.push(sorted[index]);
        } else if frequency == max_frequency && frequency > 1 {
            modes.push(sorted[index]);
        }
        index = end;
    }
    let range = sorted[count - 1] - sorted[0];
    if !range.is_finite() {
        return Err("The requested statistics exceed the finite-number range.".into());
    }
    let sample_variance =
        (count > 1).then(|| population_variance * count as f64 / (count - 1) as f64);
    if sample_variance.is_some_and(|variance| !variance.is_finite()) {
        return Err("The requested statistics exceed the finite-number range.".into());
    }
    Ok(Statistics {
        count,
        minimum: sorted[0],
        maximum: sorted[count - 1],
        mean,
        median: percentile(&sorted, 0.5),
        range,
        population_variance,
        population_standard_deviation: population_variance.sqrt(),
        sample_variance,
        sample_standard_deviation: sample_variance.map(f64::sqrt),
        q1: percentile(&sorted, 0.25),
        q3: percentile(&sorted, 0.75),
        modes: if max_frequency > 1 { modes } else { Vec::new() },
    })
}

fn percentile(sorted: &[f64], percentile: f64) -> f64 {
    let index = percentile * (sorted.len() - 1) as f64;
    let low = index.floor() as usize;
    let high = index.ceil() as usize;
    sorted[low] + (sorted[high] - sorted[low]) * (index - low as f64)
}

#[derive(Debug, Clone, Copy)]
struct Unit {
    category: &'static str,
    factor: f64,
    offset: f64,
}

pub fn convert(value: f64, from: &str, to: &str) -> Result<f64, String> {
    let from = unit(from).ok_or_else(|| format!("Unknown unit: {from}"))?;
    let to = unit(to).ok_or_else(|| format!("Unknown unit: {to}"))?;
    if from.category != to.category {
        return Err("Choose units from the same category.".into());
    }
    finite((value * from.factor + from.offset - to.offset) / to.factor)
}

fn unit(name: &str) -> Option<Unit> {
    let name = name.trim().to_ascii_lowercase();
    let (category, factor, offset) = match name.as_str() {
        "m" | "meter" | "meters" | "metre" | "metres" => ("length", 1.0, 0.0),
        "km" | "kilometer" | "kilometers" | "kilometre" | "kilometres" => ("length", 1000.0, 0.0),
        "cm" | "centimeter" | "centimeters" => ("length", 0.01, 0.0),
        "mm" | "millimeter" | "millimeters" => ("length", 0.001, 0.0),
        "mi" | "mile" | "miles" => ("length", 1609.344, 0.0),
        "ft" | "foot" | "feet" => ("length", 0.3048, 0.0),
        "in" | "inch" | "inches" => ("length", 0.0254, 0.0),
        "s" | "sec" | "second" | "seconds" => ("time", 1.0, 0.0),
        "ms" | "millisecond" | "milliseconds" => ("time", 0.001, 0.0),
        "min" | "minute" | "minutes" => ("time", 60.0, 0.0),
        "h" | "hr" | "hour" | "hours" => ("time", 3600.0, 0.0),
        "kg" | "kilogram" | "kilograms" => ("mass", 1.0, 0.0),
        "g" | "gram" | "grams" => ("mass", 0.001, 0.0),
        "mg" | "milligram" | "milligrams" => ("mass", 0.000001, 0.0),
        "lb" | "lbs" | "pound" | "pounds" => ("mass", 0.45359237, 0.0),
        "oz" | "ounce" | "ounces" => ("mass", 0.028349523125, 0.0),
        "c" | "°c" | "celsius" => ("temperature", 1.0, 273.15),
        "f" | "°f" | "fahrenheit" => ("temperature", 5.0 / 9.0, 459.67 * 5.0 / 9.0),
        "k" | "kelvin" => ("temperature", 1.0, 0.0),
        "l" | "liter" | "litre" | "liters" | "litres" => ("volume", 1.0, 0.0),
        "ml" | "milliliter" | "millilitre" | "milliliters" | "millilitres" => {
            ("volume", 0.001, 0.0)
        }
        "gal" | "gallon" | "gallons" => ("volume", 3.785411784, 0.0),
        "m/s" | "mps" => ("speed", 1.0, 0.0),
        "km/h" | "kph" => ("speed", 1.0 / 3.6, 0.0),
        "mph" => ("speed", 0.44704, 0.0),
        "m2" | "m^2" | "square meter" | "square meters" => ("area", 1.0, 0.0),
        "km2" | "km^2" | "square kilometer" | "square kilometers" => ("area", 1_000_000.0, 0.0),
        "ha" | "hectare" | "hectares" => ("area", 10_000.0, 0.0),
        "acre" | "acres" => ("area", 4046.8564224, 0.0),
        "ft2" | "ft^2" | "square foot" | "square feet" => ("area", 0.09290304, 0.0),
        "pa" | "pascal" | "pascals" => ("pressure", 1.0, 0.0),
        "kpa" => ("pressure", 1_000.0, 0.0),
        "bar" => ("pressure", 100_000.0, 0.0),
        "atm" | "atmosphere" | "atmospheres" => ("pressure", 101_325.0, 0.0),
        "psi" => ("pressure", 6894.757293168, 0.0),
        "j" | "joule" | "joules" => ("energy", 1.0, 0.0),
        "kj" | "kilojoule" | "kilojoules" => ("energy", 1_000.0, 0.0),
        "cal" | "calorie" | "calories" => ("energy", 4.184, 0.0),
        "kcal" | "kilocalorie" | "kilocalories" => ("energy", 4184.0, 0.0),
        "wh" => ("energy", 3600.0, 0.0),
        "kwh" => ("energy", 3_600_000.0, 0.0),
        "w" | "watt" | "watts" => ("power", 1.0, 0.0),
        "kw" | "kilowatt" | "kilowatts" => ("power", 1_000.0, 0.0),
        "mw" | "megawatt" | "megawatts" => ("power", 1_000_000.0, 0.0),
        "hp" | "horsepower" => ("power", 745.6998715822702, 0.0),
        "b" | "byte" | "bytes" => ("data", 1.0, 0.0),
        "kb" => ("data", 1_000.0, 0.0),
        "mb" => ("data", 1_000_000.0, 0.0),
        "gb" => ("data", 1_000_000_000.0, 0.0),
        "kib" => ("data", 1024.0, 0.0),
        "mib" => ("data", 1_048_576.0, 0.0),
        "gib" => ("data", 1_073_741_824.0, 0.0),
        "rad" | "radian" | "radians" => ("angle", 1.0, 0.0),
        "deg" | "degree" | "degrees" | "°" => ("angle", std::f64::consts::PI / 180.0, 0.0),
        _ => return None,
    };
    Some(Unit {
        category,
        factor,
        offset,
    })
}

fn parse(source: &str) -> Result<Expr, String> {
    let mut parser = Parser::new(source)?;
    let expression = parser.expression(0)?;
    if parser.peek() != &Token::End {
        return Err("Unexpected text after the expression.".into());
    }
    Ok(expression)
}

struct Parser {
    tokens: Vec<Token>,
    cursor: usize,
}

impl Parser {
    fn new(source: &str) -> Result<Self, String> {
        let chars: Vec<char> = source.chars().collect();
        let mut tokens = Vec::new();
        let mut i = 0;
        while i < chars.len() {
            let ch = chars[i];
            if ch.is_whitespace() {
                i += 1;
            } else if ch.is_ascii_digit()
                || (ch == '.' && chars.get(i + 1).is_some_and(char::is_ascii_digit))
            {
                let start = i;
                i += 1;
                while chars
                    .get(i)
                    .is_some_and(|c| c.is_ascii_digit() || *c == '.')
                {
                    i += 1;
                }
                if chars.get(i).is_some_and(|c| *c == 'e' || *c == 'E') {
                    i += 1;
                    if chars.get(i).is_some_and(|c| *c == '+' || *c == '-') {
                        i += 1;
                    }
                    let exponent_start = i;
                    while chars.get(i).is_some_and(char::is_ascii_digit) {
                        i += 1;
                    }
                    if exponent_start == i {
                        return Err("A scientific-notation exponent needs digits.".into());
                    }
                }
                let number: String = chars[start..i].iter().collect();
                tokens.push(Token::Number(
                    number
                        .parse()
                        .map_err(|_| format!("Invalid number: {number}"))?,
                ));
            } else if ch.is_alphabetic() || ch == '_' || ch == 'π' {
                let start = i;
                i += 1;
                while chars
                    .get(i)
                    .is_some_and(|c| c.is_alphanumeric() || *c == '_')
                {
                    i += 1;
                }
                let name: String = chars[start..i].iter().collect::<String>().to_lowercase();
                tokens.push(Token::Name(if name == "π" { "pi".into() } else { name }));
            } else {
                tokens.push(match ch {
                    '+' => Token::Plus,
                    '-' | '−' => Token::Minus,
                    '*' | '×' => Token::Star,
                    '/' | '÷' => Token::Slash,
                    '%' => Token::Percent,
                    '^' => Token::Caret,
                    '!' => Token::Bang,
                    '(' => Token::LeftParen,
                    ')' => Token::RightParen,
                    ',' => Token::Comma,
                    '√' => Token::SquareRoot,
                    _ => return Err(format!("Unsupported character: {ch}")),
                });
                i += 1;
            }
        }
        tokens.push(Token::End);
        Ok(Self { tokens, cursor: 0 })
    }

    fn peek(&self) -> &Token {
        &self.tokens[self.cursor]
    }

    fn take(&mut self) -> Token {
        let token = self.tokens[self.cursor].clone();
        self.cursor += 1;
        token
    }

    fn expression(&mut self, min_precedence: u8) -> Result<Expr, String> {
        let mut left = match self.take() {
            Token::Number(value) => Expr::Number(value),
            Token::Name(name) if self.peek() == &Token::LeftParen => {
                self.take();
                let mut args = Vec::new();
                if self.peek() != &Token::RightParen {
                    loop {
                        args.push(self.expression(0)?);
                        if self.peek() != &Token::Comma {
                            break;
                        }
                        self.take();
                    }
                }
                if self.take() != Token::RightParen {
                    return Err("Missing closing parenthesis.".into());
                }
                Expr::Call(name, args)
            }
            Token::Name(name) => match name.as_str() {
                "pi" => Expr::Number(std::f64::consts::PI),
                "e" => Expr::Number(std::f64::consts::E),
                "tau" => Expr::Number(std::f64::consts::TAU),
                "phi" => Expr::Number((1.0 + 5.0_f64.sqrt()) / 2.0),
                "c0" => Expr::Number(299_792_458.0),
                "g_n" => Expr::Number(6.67430e-11),
                "h_planck" => Expr::Number(6.62607015e-34),
                "k_b" => Expr::Number(1.380649e-23),
                "n_a" => Expr::Number(6.02214076e23),
                "q_e" => Expr::Number(1.602176634e-19),
                "r_gas" => Expr::Number(8.31446261815324),
                "g0" => Expr::Number(9.80665),
                "mu_0" => Expr::Number(1.25663706127e-6),
                "epsilon_0" => Expr::Number(8.8541878128e-12),
                "m_u" => Expr::Number(1.66053906660e-27),
                "sigma_sb" => Expr::Number(5.670374419e-8),
                "alpha_f" => Expr::Number(7.2973525693e-3),
                "a0" => Expr::Number(5.29177210903e-11),
                _ => Expr::Variable(name),
            },
            Token::Minus => Expr::Unary('-', Box::new(self.expression(25)?)),
            Token::Plus => self.expression(25)?,
            Token::SquareRoot => Expr::Call("sqrt".into(), vec![self.expression(25)?]),
            Token::LeftParen => {
                let expression = self.expression(0)?;
                if self.take() != Token::RightParen {
                    return Err("Missing closing parenthesis.".into());
                }
                expression
            }
            _ => {
                return Err(
                    "Expected a number, constant, function, or parenthesized expression.".into(),
                );
            }
        };

        loop {
            if self.peek() == &Token::Bang && min_precedence <= 40 {
                self.take();
                left = Expr::Factorial(Box::new(left));
                continue;
            }
            let (operator, precedence, right_associative, implicit) = match self.peek() {
                Token::Plus => ('+', 10, false, false),
                Token::Minus => ('-', 10, false, false),
                Token::Star => ('*', 20, false, false),
                Token::Slash => ('/', 20, false, false),
                Token::Percent => ('%', 20, false, false),
                Token::Caret => ('^', 30, true, false),
                token if begins_expression(token) => ('*', 20, false, true),
                _ => break,
            };
            if precedence < min_precedence {
                break;
            }
            if !implicit {
                self.take();
            }
            let next_min = if right_associative {
                precedence
            } else {
                precedence + 1
            };
            let right = self.expression(next_min)?;
            left = Expr::Binary(operator, Box::new(left), Box::new(right));
        }
        Ok(left)
    }
}

fn begins_expression(token: &Token) -> bool {
    matches!(token, Token::Number(_) | Token::Name(_) | Token::LeftParen)
}

fn evaluate_expr(expression: &Expr) -> Result<f64, String> {
    match expression {
        Expr::Number(value) => Ok(*value),
        Expr::Variable(name) => Err(format!("Unknown variable: {name}")),
        Expr::Unary('-', value) => Ok(-evaluate_expr(value)?),
        Expr::Unary(_, _) => unreachable!(),
        Expr::Binary(operator, left, right) => {
            let left = evaluate_expr(left)?;
            let right = evaluate_expr(right)?;
            let result = match operator {
                '+' => left + right,
                '-' => left - right,
                '*' => left * right,
                '/' if right != 0.0 => left / right,
                '/' => return Err("Division by zero.".into()),
                '%' if right != 0.0 => left % right,
                '%' => return Err("Remainder by zero.".into()),
                '^' => left.powf(right),
                _ => unreachable!(),
            };
            finite(result)
        }
        Expr::Factorial(value) => factorial(evaluate_expr(value)?),
        Expr::Call(name, args) => {
            let values = args
                .iter()
                .map(evaluate_expr)
                .collect::<Result<Vec<_>, _>>()?;
            call(name, &values)
        }
    }
}

fn call(name: &str, args: &[f64]) -> Result<f64, String> {
    let one = || {
        args.first()
            .copied()
            .filter(|_| args.len() == 1)
            .ok_or_else(|| format!("{name} expects one argument."))
    };
    let result = match name {
        "abs" => one()?.abs(),
        "sqrt" => one()?.sqrt(),
        "cbrt" => one()?.cbrt(),
        "sin" => one()?.sin(),
        "cos" => one()?.cos(),
        "tan" => one()?.tan(),
        "sind" => one()?.to_radians().sin(),
        "cosd" => one()?.to_radians().cos(),
        "tand" => one()?.to_radians().tan(),
        "asin" => one()?.asin(),
        "acos" => one()?.acos(),
        "atan" => one()?.atan(),
        "asind" => one()?.asin().to_degrees(),
        "acosd" => one()?.acos().to_degrees(),
        "atand" => one()?.atan().to_degrees(),
        "sinh" => one()?.sinh(),
        "cosh" => one()?.cosh(),
        "tanh" => one()?.tanh(),
        "ln" => one()?.ln(),
        "log" => match args {
            [value] => value.log10(),
            [value, base] => value.log(*base),
            _ => return Err("log expects one or two arguments.".into()),
        },
        "log2" => one()?.log2(),
        "log10" => one()?.log10(),
        "exp" => one()?.exp(),
        "floor" => one()?.floor(),
        "ceil" => one()?.ceil(),
        "round" => one()?.round(),
        "trunc" => one()?.trunc(),
        "sign" => one()?.signum(),
        "min" if !args.is_empty() => args.iter().copied().fold(f64::INFINITY, f64::min),
        "max" if !args.is_empty() => args.iter().copied().fold(f64::NEG_INFINITY, f64::max),
        "pow" => match args {
            [base, exponent] => base.powf(*exponent),
            _ => return Err("pow expects two arguments.".into()),
        },
        "hypot" => match args {
            [x, y] => x.hypot(*y),
            _ => return Err("hypot expects two arguments.".into()),
        },
        "root" => match args {
            [value, degree] if *degree != 0.0 => {
                if *value < 0.0 && degree.fract() == 0.0 && (*degree as i64) % 2 != 0 {
                    -(-value).powf(1.0 / degree)
                } else {
                    value.powf(1.0 / degree)
                }
            }
            _ => return Err("root expects a value and a nonzero degree.".into()),
        },
        "atan2" => match args {
            [y, x] => y.atan2(*x),
            _ => return Err("atan2 expects two arguments.".into()),
        },
        _ => return Err(format!("Unknown function: {name}")),
    };
    finite(result)
}

fn factorial(value: f64) -> Result<f64, String> {
    if value < 0.0 || value.fract() != 0.0 || value > 170.0 {
        return Err("Factorial requires a whole number from 0 to 170.".into());
    }
    Ok((1..=value as u64).fold(1.0, |product, n| product * n as f64))
}

fn finite(value: f64) -> Result<f64, String> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err("The result is outside the real finite-number range.".into())
    }
}

fn derivative(expression: &Expr, variable: &str) -> Result<Expr, String> {
    let zero = Expr::Number(0.0);
    let one = Expr::Number(1.0);
    Ok(match expression {
        Expr::Number(_) => zero,
        Expr::Variable(name) => Expr::Number(if name == variable { 1.0 } else { 0.0 }),
        Expr::Unary('-', value) => Expr::Unary('-', Box::new(derivative(value, variable)?)),
        Expr::Unary(_, _) => unreachable!(),
        Expr::Binary('+', left, right) => Expr::Binary(
            '+',
            Box::new(derivative(left, variable)?),
            Box::new(derivative(right, variable)?),
        ),
        Expr::Binary('-', left, right) => Expr::Binary(
            '-',
            Box::new(derivative(left, variable)?),
            Box::new(derivative(right, variable)?),
        ),
        Expr::Binary('*', left, right) => Expr::Binary(
            '+',
            Box::new(Expr::Binary(
                '*',
                Box::new(derivative(left, variable)?),
                right.clone(),
            )),
            Box::new(Expr::Binary(
                '*',
                left.clone(),
                Box::new(derivative(right, variable)?),
            )),
        ),
        Expr::Binary('/', left, right) => Expr::Binary(
            '/',
            Box::new(Expr::Binary(
                '-',
                Box::new(Expr::Binary(
                    '*',
                    Box::new(derivative(left, variable)?),
                    right.clone(),
                )),
                Box::new(Expr::Binary(
                    '*',
                    left.clone(),
                    Box::new(derivative(right, variable)?),
                )),
            )),
            Box::new(Expr::Binary(
                '^',
                right.clone(),
                Box::new(Expr::Number(2.0)),
            )),
        ),
        Expr::Binary('^', base, exponent) => {
            let base_derivative = derivative(base, variable)?;
            let exponent_derivative = derivative(exponent, variable)?;
            if let Expr::Number(power) = exponent.as_ref() {
                Expr::Binary(
                    '*',
                    Box::new(Expr::Binary(
                        '*',
                        Box::new(Expr::Number(*power)),
                        Box::new(Expr::Binary(
                            '^',
                            base.clone(),
                            Box::new(Expr::Number(power - 1.0)),
                        )),
                    )),
                    Box::new(base_derivative),
                )
            } else {
                Expr::Binary(
                    '*',
                    Box::new(Expr::Binary('^', base.clone(), exponent.clone())),
                    Box::new(Expr::Binary(
                        '+',
                        Box::new(Expr::Binary(
                            '*',
                            Box::new(exponent_derivative),
                            Box::new(Expr::Call("ln".into(), vec![base.as_ref().clone()])),
                        )),
                        Box::new(Expr::Binary(
                            '/',
                            Box::new(Expr::Binary(
                                '*',
                                exponent.clone(),
                                Box::new(base_derivative),
                            )),
                            base.clone(),
                        )),
                    )),
                )
            }
        }
        Expr::Binary(operator, _, _) => {
            return Err(format!(
                "Symbolic differentiation does not support the {operator} operator."
            ));
        }
        Expr::Factorial(_) => {
            return Err("Symbolic differentiation does not support factorial.".into());
        }
        Expr::Call(name, args) => {
            if args.len() != 1 {
                return Err("Differentiate functions with one argument at a time.".into());
            }
            let arg = &args[0];
            let arg_derivative = derivative(arg, variable)?;
            let outer = match name.as_str() {
                "sin" => Expr::Call("cos".into(), vec![arg.clone()]),
                "cos" => Expr::Unary('-', Box::new(Expr::Call("sin".into(), vec![arg.clone()]))),
                "tan" => Expr::Binary(
                    '/',
                    Box::new(one),
                    Box::new(Expr::Binary(
                        '^',
                        Box::new(Expr::Call("cos".into(), vec![arg.clone()])),
                        Box::new(Expr::Number(2.0)),
                    )),
                ),
                "asin" => Expr::Binary(
                    '/',
                    Box::new(one),
                    Box::new(Expr::Call(
                        "sqrt".into(),
                        vec![Expr::Binary(
                            '-',
                            Box::new(Expr::Number(1.0)),
                            Box::new(Expr::Binary(
                                '^',
                                Box::new(arg.clone()),
                                Box::new(Expr::Number(2.0)),
                            )),
                        )],
                    )),
                ),
                "acos" => Expr::Unary(
                    '-',
                    Box::new(Expr::Binary(
                        '/',
                        Box::new(one),
                        Box::new(Expr::Call(
                            "sqrt".into(),
                            vec![Expr::Binary(
                                '-',
                                Box::new(Expr::Number(1.0)),
                                Box::new(Expr::Binary(
                                    '^',
                                    Box::new(arg.clone()),
                                    Box::new(Expr::Number(2.0)),
                                )),
                            )],
                        )),
                    )),
                ),
                "atan" => Expr::Binary(
                    '/',
                    Box::new(one),
                    Box::new(Expr::Binary(
                        '+',
                        Box::new(Expr::Number(1.0)),
                        Box::new(Expr::Binary(
                            '^',
                            Box::new(arg.clone()),
                            Box::new(Expr::Number(2.0)),
                        )),
                    )),
                ),
                "ln" => Expr::Binary('/', Box::new(one), Box::new(arg.clone())),
                "log" | "log10" => Expr::Binary(
                    '/',
                    Box::new(one),
                    Box::new(Expr::Binary(
                        '*',
                        Box::new(arg.clone()),
                        Box::new(Expr::Call("ln".into(), vec![Expr::Number(10.0)])),
                    )),
                ),
                "exp" => Expr::Call("exp".into(), vec![arg.clone()]),
                "sqrt" => Expr::Binary(
                    '/',
                    Box::new(one),
                    Box::new(Expr::Binary(
                        '*',
                        Box::new(Expr::Number(2.0)),
                        Box::new(Expr::Call("sqrt".into(), vec![arg.clone()])),
                    )),
                ),
                _ => return Err(format!("Symbolic differentiation does not support {name}.")),
            };
            Expr::Binary('*', Box::new(outer), Box::new(arg_derivative))
        }
    })
}

fn simplify_expr(expression: Expr) -> Expr {
    match expression {
        Expr::Unary('-', value) => match simplify_expr(*value) {
            Expr::Number(value) => Expr::Number(-value),
            Expr::Unary('-', inner) => *inner,
            value => Expr::Unary('-', Box::new(value)),
        },
        Expr::Binary(operator, left, right) => {
            let left = simplify_expr(*left);
            let right = simplify_expr(*right);
            if let (Expr::Number(a), Expr::Number(b)) = (&left, &right) {
                let result = match operator {
                    '+' => Some(a + b),
                    '-' => Some(a - b),
                    '*' => Some(a * b),
                    '/' if *b != 0.0 => Some(a / b),
                    '^' => Some(a.powf(*b)),
                    _ => None,
                };
                if let Some(value) = result.filter(|value| value.is_finite()) {
                    return Expr::Number(value);
                }
            }
            match (operator, &left, &right) {
                ('+', _, Expr::Number(0.0)) | ('-', _, Expr::Number(0.0)) => left,
                ('+', Expr::Number(0.0), _) | ('*', Expr::Number(1.0), _) => right,
                ('*', _, Expr::Number(1.0)) | ('/', _, Expr::Number(1.0)) => left,
                ('*', Expr::Number(0.0), _) | ('*', _, Expr::Number(0.0)) => Expr::Number(0.0),
                ('^', _, Expr::Number(1.0)) => left,
                ('^', _, Expr::Number(0.0)) => Expr::Number(1.0),
                _ => Expr::Binary(operator, Box::new(left), Box::new(right)),
            }
        }
        Expr::Factorial(value) => match simplify_expr(*value) {
            Expr::Number(value) => factorial(value)
                .map(Expr::Number)
                .unwrap_or_else(|_| Expr::Factorial(Box::new(Expr::Number(value)))),
            value => Expr::Factorial(Box::new(value)),
        },
        Expr::Call(name, args) => {
            let args = args.into_iter().map(simplify_expr).collect::<Vec<_>>();
            if args.iter().all(|arg| matches!(arg, Expr::Number(_))) {
                let values = args
                    .iter()
                    .map(|arg| match arg {
                        Expr::Number(value) => *value,
                        _ => unreachable!(),
                    })
                    .collect::<Vec<_>>();
                if let Ok(value) = call(&name, &values) {
                    return Expr::Number(value);
                }
            }
            Expr::Call(name, args)
        }
        expression => expression,
    }
}

fn format_expr(expression: &Expr) -> String {
    match expression {
        Expr::Number(value) => format_number(*value),
        Expr::Variable(name) => name.clone(),
        Expr::Unary('-', value) => format!("-{}", wrap(value)),
        Expr::Unary(_, _) => unreachable!(),
        Expr::Binary(operator, left, right) => {
            format!("{} {operator} {}", wrap(left), wrap(right))
        }
        Expr::Factorial(value) => format!("{}!", wrap(value)),
        Expr::Call(name, args) => format!(
            "{name}({})",
            args.iter().map(format_expr).collect::<Vec<_>>().join(", ")
        ),
    }
}

fn wrap(expression: &Expr) -> String {
    match expression {
        Expr::Number(_) | Expr::Variable(_) | Expr::Call(_, _) | Expr::Factorial(_) => {
            format_expr(expression)
        }
        _ => format!("({})", format_expr(expression)),
    }
}

pub(crate) fn format_number(value: f64) -> String {
    if value == 0.0 {
        return "0".into();
    }
    if value.fract() == 0.0 && value.abs() < 1e15 {
        format!("{value:.0}")
    } else if value.abs() < 1e-9 || value.abs() >= 1e15 {
        let formatted = format!("{value:.10e}");
        let (mantissa, exponent) = formatted.split_once('e').expect("scientific format has e");
        format!(
            "{}e{}",
            mantissa.trim_end_matches('0').trim_end_matches('.'),
            exponent.trim_start_matches('+')
        )
    } else {
        let formatted = format!("{value:.12}");
        formatted
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_owned()
    }
}

fn polynomial(expression: &Expr, variable: &str) -> Result<[f64; 3], String> {
    match expression {
        Expr::Number(value) => Ok([*value, 0.0, 0.0]),
        Expr::Variable(name) if name == variable => Ok([0.0, 1.0, 0.0]),
        Expr::Variable(name) => Err(format!("Unknown variable in equation: {name}")),
        Expr::Unary('-', value) => Ok(polynomial(value, variable)?.map(|coefficient| -coefficient)),
        Expr::Unary(_, _) => unreachable!(),
        Expr::Binary(operator, left, right) => {
            let left = polynomial(left, variable)?;
            let right = polynomial(right, variable)?;
            match operator {
                '+' => Ok(std::array::from_fn(|i| left[i] + right[i])),
                '-' => Ok(std::array::from_fn(|i| left[i] - right[i])),
                '*' => multiply_polynomials(left, right),
                '/' if right[1] == 0.0 && right[2] == 0.0 && right[0] != 0.0 => {
                    Ok(left.map(|coefficient| coefficient / right[0]))
                }
                '^' if right[1] == 0.0
                    && right[2] == 0.0
                    && right[0] >= 0.0
                    && right[0] <= 2.0
                    && right[0].fract() == 0.0 =>
                {
                    let mut result = [1.0, 0.0, 0.0];
                    for _ in 0..right[0] as usize {
                        result = multiply_polynomials(result, left)?;
                    }
                    Ok(result)
                }
                _ => Err("Only linear and quadratic equations are supported.".into()),
            }
        }
        Expr::Factorial(_) | Expr::Call(_, _) => {
            Err("Use a polynomial expression with no functions or factorials.".into())
        }
    }
}

fn multiply_polynomials(left: [f64; 3], right: [f64; 3]) -> Result<[f64; 3], String> {
    let mut result = [0.0; 3];
    for i in 0..3 {
        for j in 0..3 {
            if i + j > 2 && left[i] != 0.0 && right[j] != 0.0 {
                return Err("Only linear and quadratic equations are supported.".into());
            }
            if i + j <= 2 {
                result[i + j] += left[i] * right[j];
            }
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scientific_expressions_support_functions_constants_and_implicit_products() {
        assert_eq!(evaluate("2pi").unwrap(), std::f64::consts::TAU);
        assert_eq!(evaluate("sqrt(81) + 2^3!").unwrap(), 73.0);
        assert_eq!(evaluate("sin(pi / 2)").unwrap(), 1.0);
        assert_eq!(evaluate("sind(90)").unwrap(), 1.0);
        assert_eq!(evaluate("log(100) + ln(e)").unwrap(), 3.0);
        assert_eq!(evaluate("hypot(3, 4)").unwrap(), 5.0);
        assert_eq!(evaluate("root(-8, 3)").unwrap(), -2.0);
        assert_eq!(format_number(evaluate("1e-13").unwrap()), "1e-13");
    }

    #[test]
    fn rejects_invalid_and_non_real_results_explicitly() {
        assert!(evaluate("1 / 0").unwrap_err().contains("zero"));
        assert!(evaluate("sqrt(-1)").is_err());
        assert!(
            evaluate("unknown(2)")
                .unwrap_err()
                .contains("Unknown function")
        );
        assert!(evaluate("x + 2").unwrap_err().contains("Unknown variable"));
    }

    #[test]
    fn symbolic_tools_simplify_differentiate_and_solve_real_quadratics() {
        assert_eq!(simplify("2 + 3 * 4").unwrap(), "14");
        assert_eq!(differentiate("x^3 + 2x", "x").unwrap(), "(3 * (x ^ 2)) + 2");
        assert_eq!(solve_real("x^2 - 5x + 6 = 0", "x").unwrap(), [2.0, 3.0]);
        assert_eq!(solve_real("2x + 4 = 0", "x").unwrap(), [-2.0]);
        assert_eq!(solve_real("1e-20x = 1", "x").unwrap(), [1e20]);
        assert!(solve_real("x^2 + 1 = 0", "x").unwrap().is_empty());
        assert!(differentiate("x!", "x").is_err());
    }

    #[test]
    fn greek_variables_and_scientific_constants_work_offline() {
        assert_eq!(evaluate("c0"), Ok(299_792_458.0));
        assert_eq!(evaluate("k_b"), Ok(1.380649e-23));
        assert_eq!(differentiate("α^2 + 2α", "Α").unwrap(), "(2 * α) + 2");
        assert_eq!(solve_real("α^2 - 5α + 6 = 0", "Α").unwrap(), [2.0, 3.0]);
    }

    #[test]
    fn statistics_include_population_and_sample_measures_and_quartiles() {
        let stats = statistics(&[1.0, 2.0, 3.0, 4.0]).unwrap();
        assert_eq!(stats.count, 4);
        assert_eq!(stats.mean, 2.5);
        assert_eq!(stats.median, 2.5);
        assert_eq!(stats.population_variance, 1.25);
        assert_eq!(stats.population_standard_deviation, 1.25_f64.sqrt());
        assert_eq!(stats.sample_variance, Some(5.0 / 3.0));
        assert_eq!((stats.q1, stats.q3), (1.75, 3.25));
        assert!(stats.modes.is_empty());
        assert_eq!(statistics(&[2.0, 3.0, 3.0, 4.0]).unwrap().modes, [3.0]);
    }

    #[test]
    fn common_units_convert_with_offsets_and_validate_categories() {
        assert!((convert(1.0, "mi", "km").unwrap() - 1.609344).abs() < 1e-12);
        assert!((convert(32.0, "F", "C").unwrap()).abs() < 1e-10);
        assert_eq!(convert(100.0, "kPa", "bar").unwrap(), 1.0);
        assert_eq!(convert(1.0, "ha", "m2").unwrap(), 10_000.0);
        assert_eq!(
            convert(1.0, "km", "min").unwrap_err(),
            "Choose units from the same category."
        );
    }
}
