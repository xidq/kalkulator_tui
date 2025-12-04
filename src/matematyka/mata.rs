use color_eyre::{eyre, Report};
use ::f256::f256;
use ::f256::consts::{PI,E, PHI};

pub fn matematyczne_przetwarzanie(wejście: String) -> Result<String, eyre::Error> {

    // let separator_ze_znaczkami:Vec<&str> = wejście.split(['+','/','*','-']).collect();

    // let odosobnienie = match tokenize(wejście
    //                                 .clone()
    //                                 .to_lowercase()
    //                                 .replace(" ","")
    //                                 .replace(",",".")
    //                                 .replace(":","/")
    //                                 .replace(r"\","/")){
    //     Ok(x) =>x,
    //     Err(why) => vec!(why),
    // };

    let odosobnienie = tokenize(wejście
        .clone()
        .to_lowercase()
        .replace(" ","")
        .replace(",",".")
        .replace(":","/")
        .replace(r"\","/")).map_err(|e| eyre::eyre!(e))?;

    // let nazwane = match nazwane_elementy(odosobnienie){
    //     Ok(x) => x,
    //     Err(why) => return Err(why),
    // };

    let nazwane = nazwane_elementy(odosobnienie).map_err(|e| eyre::eyre!(e))?;


    // let potęgowanie =  match reduce_pow(odosobnienie) {
    //     Ok(value) => value,
    //     Err(err) => {
    //         eprintln!("{}", err);
    //         return Err(err);
    //     }
    // };
    let nawiasy = eval_parentheses(nazwane).map_err(|e| eyre::eyre!(e))?;

    let potęgowanie = reduce_pow(nawiasy).map_err(|e| eyre::eyre!(e))?;

    let mnożenie = reduce_mul_div(potęgowanie).map_err(|e| eyre::eyre!(e))?;

    let dodawanie:f256 = eval_add_sub(mnożenie).map_err(|e| eyre::eyre!(e))?;

    let trimmm = format!("{:.5}",dodawanie);

    let czyszczenie = trimmm.trim_end_matches("0").trim_end_matches('.');

    let wyjście = wejście
        .replace(",",".")
        .replace("-"," - ")
        .replace("+"," + ")
        .replace("/"," / ")
        .replace("*"," * ")
        .replace(r"\"," / ")
        .replace(":"," / ")
        .replace("pi","π")
        .replace("phi","φ")
        .replace("sqrt","√")
        + " = " + czyszczenie.to_string().as_str();

    let wyjscie_sformatowane = wyjście;

    Ok(wyjscie_sformatowane)

}

fn tokenize(expr: String) -> Result<Vec<String>, String> {
    let expr = expr.replace(",", ".");
    let chars: Vec<char> = expr.chars().collect();
    let mut tokens: Vec<String> = Vec::new();
    let mut i = 0;

    while i < chars.len() {
        let c = chars[i];

        // obsługa funkcji sqrt
        if i + 3 < chars.len() && chars[i..i+4].iter().collect::<String>() == "sqrt" {
            tokens.push("sqrt".to_string());
            i += 4;
            continue;
        }

        // obsługa stałych "pi" i "e"
        if i + 1 < chars.len() && chars[i..i+2].iter().collect::<String>() == "pi" {
            tokens.push("pi".to_string());
            i += 2;
            continue;
        }
        if c == 'e' {
            tokens.push("e".to_string());
            i += 1;
            continue;
        }

        if i + 3 < chars.len() && chars[i..i+3].iter().collect::<String>() == "phi" {
            tokens.push("phi".to_string());
            i += 3;
            continue;
        }

        // liczba (z unary minus)
        if c.is_ascii_digit()
            || (c == '-' && (tokens.is_empty() || "+-*/^(".contains(tokens.last().unwrap().as_str())))
        {
            let mut num = String::new();
            num.push(c);
            i += 1;

            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                num.push(chars[i]);
                i += 1;
            }

            tokens.push(num);
            continue;
        }

        // operator
        if "+-*/^".contains(c) {
            tokens.push(c.to_string());
            i += 1;
            continue;
        }

        // nawias
        if c == '(' || c == ')' {
            tokens.push(c.to_string());
            i += 1;
            continue;
        }

        // jeśli nic powyżej nie pasuje, zbierz wszystkie kolejne litery jako "nieznany token"
        if c.is_ascii_alphabetic() {
            let mut unknown = String::new();
            while i < chars.len() && chars[i].is_ascii_alphabetic() {
                unknown.push(chars[i]);
                i += 1;
            }
            return Err(format!("Nieznany token w wyrażeniu: '{}'", unknown));
        }

        // inne znaki niepoprawne
        return Err(format!("Nieznany znak w wyrażeniu: '{}'", c));
    }

    Ok(tokens)

}


// fn tokenize(expr: String) -> Result<Vec<String>, String> {
//     let chars: Vec<char> = expr.replace(",", ".").chars().collect();
//     let mut tokens: Vec<String> = Vec::new();
//     let mut i = 0;
//
//     while i < chars.len() {
//         let c = chars[i];
//
//         // obsługa funkcji sqrt
//         if i + 3 < chars.len() && &expr[i..i + 4] == "sqrt" {
//             tokens.push("sqrt".to_string());
//             i += 4;
//             continue;
//         }
//         // obsługa stałych "pi" i "e"
//         if i + 1 < chars.len() && &expr[i..i + 2] == "pi" {
//             tokens.push("pi".to_string());
//             i += 2;
//             continue;
//         }
//         if c == 'e' {
//             tokens.push("e".to_string());
//             i += 1;
//             continue;
//         }
//
//         // nawias
//         if c == '(' || c == ')' {
//             tokens.push(c.to_string());
//             i += 1;
//             continue;
//         }
//
//         // liczba (z unary minus)
//         if c.is_ascii_digit()
//             || (c == '-' && (tokens.is_empty() || "+-*/^(".contains(tokens.last().unwrap().as_str())))
//         {
//             let mut num = String::new();
//             num.push(c);
//             i += 1;
//
//             while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
//                 num.push(chars[i]);
//                 i += 1;
//             }
//
//             tokens.push(num);
//             continue;
//         }
//
//         // operator
//         if "+-*/^".contains(c) {
//             tokens.push(c.to_string());
//             i += 1;
//             continue;
//         }
//
//         return Err(format!("Nieznany znak w wyrażeniu: '{}'", c));
//
//     }
//
//     Ok(tokens)
// }


fn nazwane_elementy(mut xoxo: Vec<String>) -> Result<Vec<String>, Report> {
    for elem in xoxo.iter_mut() {
        *elem = elem.replace("pi", PI.to_string().as_str());
        *elem = elem.replace("phi", PHI.to_string().as_str());
        *elem = elem.replace("e", E.to_string().as_str());
    }
    Ok(xoxo)
}


fn eval_parentheses(mut tokens: Vec<String>) -> Result<Vec<String>, Report> {
    loop {
        // najpierw obsługa sqrt
        if let Some(pos) = tokens.iter().position(|t| t == "sqrt") {
            if pos + 1 >= tokens.len() || tokens[pos + 1] != "(" {
                return Err(Report::msg("sqrt musi być w formie sqrt(...)"));
            }

            // znajdź odpowiadający nawias
            let mut depth = 0;
            let mut end = pos + 1;
            for i in pos+1..tokens.len() {
                if tokens[i] == "(" { depth += 1; }
                if tokens[i] == ")" { depth -= 1; }
                if depth == 0 { end = i; break; }
            }

            if depth != 0 {
                return Err(Report::msg("Brakujący ')' dla sqrt"));
            }

            let inside = tokens[pos + 2 .. end].to_vec(); // zawartość nawiasu
            let mut reduced = reduce_pow(inside)?;
            reduced = reduce_mul_div(reduced)?;
            let value:f256 = eval_add_sub(reduced)?;
            let result:f256 = value.sqrt();

            tokens.splice(pos ..= end, [result.to_string()]);
            continue; // restart pętli
        }

        // dalej obsługa zwykłych nawiasów
        let close = match tokens.iter().position(|t| t == ")") {
            Some(i) => i,
            None => break,
        };

        let open = match tokens[..close].iter().rposition(|t| t == "(") {
            Some(i) => i,
            None => return Err(Report::msg("Znaleziono ')' bez '('")),
        };

        let inside = tokens[open + 1 .. close].to_vec();
        let mut reduced = reduce_pow(inside)?;
        reduced = reduce_mul_div(reduced)?;
        let value:f256 = eval_add_sub(reduced)?;

        tokens.splice(open ..= close, [value.to_string()]);
    }

    Ok(tokens)
}





fn reduce_pow(mut tokens: Vec<String>) -> Result<Vec<String>, Report> {
    let mut i = tokens.len();

    while i > 0 {
        i -= 1;

        if tokens[i] == "^" {
            if i == 0 {
                return Err(Report::msg("Brak lewego argumentu dla operatora ^"));
            }

            if i + 1 >= tokens.len() {
                return Err(Report::msg("Brak prawego argumentu dla operatora ^"));
            }

            let left: f64 = tokens[i - 1]
                .parse()
                .map_err(|_| Report::msg(format!("Nie można sparsować liczby: '{}'", tokens[i - 1])))?;

            let right: f64 = tokens[i + 1]
                .parse()
                .map_err(|_| Report::msg(format!("Nie można sparsować liczby: '{}'", tokens[i + 1])))?;

            let result:f256 = left.powf(right).into();

            tokens.splice(i - 1..=i + 1, [result.to_string()]);
            i = tokens.len();
        }
    }

    Ok(tokens)
}


fn reduce_mul_div(mut tokens: Vec<String>) -> Result<Vec<String>, Report> {
    let mut i = 0;

    while i < tokens.len() {
        if tokens[i] == "*" || tokens[i] == "/" {
            // sprawdzenie indeksów
            if i == 0 {
                return Err(Report::msg("Brak lewego argumentu dla operatora * lub /"));
            }

            if i + 1 >= tokens.len() {
                return Err(Report::msg("Brak prawego argumentu dla operatora * lub /"));
            }

            // parsowanie lewej liczby
            let left: f256 = tokens[i - 1]
                .parse()
                .map_err(|_| Report::msg(format!("Nie można sparsować liczby: '{}'", tokens[i - 1])))?;

            // parsowanie prawej liczby
            let right: f256 = tokens[i + 1]
                .parse()
                .map_err(|_| Report::msg(format!("Nie można sparsować liczby: '{}'", tokens[i + 1])))?;

            // obliczenie wyniku
            let result = if tokens[i] == "*" {
                left * right
            } else {
                left / right
            };

            // zamiana trzech tokenów w jeden
            tokens.splice(i - 1..=i + 1, [result.to_string()]);

            // restart analizy od początku
            i = 0;
        } else {
            i += 1;
        }
    }

    Ok(tokens)
}
fn eval_add_sub(tokens: Vec<String>) -> Result<f256, Report> {
    if tokens.is_empty() {
        return Err(Report::msg("Brak tokenów do obliczenia"));
    }

    // pierwszy operand
    let mut total: f256 = tokens[0]
        .parse()
        .map_err(|_| Report::msg(format!("Nie można sparsować liczby: '{}'", tokens[0])))?;

    let mut i = 1;

    while i < tokens.len() {
        if i + 1 >= tokens.len() {
            return Err(Report::msg("Operator + lub - bez prawego argumentu"));
        }

        let op = &tokens[i];

        if op != "+" && op != "-" {
            return Err(Report::msg(format!("Nieznany operator: '{}'", op)));
        }

        let val: f256 = tokens[i + 1]
            .parse()
            .map_err(|_| Report::msg(format!("Nie można sparsować liczby: '{}'", tokens[i + 1])))?;

        match op.as_str() {
            "+" => total += val,
            "-" => total -= val,
            _ => unreachable!(), // sprawdzone wyżej
        }

        i += 2;
    }

    Ok(total)

}

