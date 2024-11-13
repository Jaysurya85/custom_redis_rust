use crate::resp_data::RespDataType;

pub fn convert_to_string(resp_input: &str) -> String {
    let split_resp_input: Vec<&str> = resp_input.split("\r\n").collect();
    let mut ind = 0;
    let mut string_input = String::new();
    while ind < split_resp_input.len() - 1 {
        if let Some(ch) = split_resp_input[ind].chars().nth(0) {
            let data_type: RespDataType = ch.into();
            string_input.push_str(match data_type {
                RespDataType::SimpleString => convert_simple_string(&split_resp_input, &mut ind),
                RespDataType::BulkString => convert_bulk_string(&split_resp_input, &mut ind),
                RespDataType::Arrays => convert_array(&split_resp_input, &mut ind),
                RespDataType::Unknown => {
                    ind += 1;
                    continue;
                }
            });
            string_input.push(' ');
        }
    }
    string_input.trim().to_string()
}

pub fn convert_to_resp(string_response: &str, resp_data_type_to_convert: RespDataType) -> String {
    match resp_data_type_to_convert {
        RespDataType::SimpleString => {
            convert_string_to_simple_string(string_response, RespDataType::SimpleString.into())
        }
        RespDataType::BulkString => {
            convert_string_to_bulk_string(string_response, RespDataType::BulkString.into())
        }
        _ => panic!("cannot convert to the resp data type"),
    }
}

fn convert_string_to_bulk_string(string_response: &str, resp_char: char) -> String {
    let mut output_string = String::new();
    output_string.push(resp_char);
    if string_response.len() > 0 {
        output_string.push_str(&string_response.len().to_string());
        output_string.push_str("\r\n");
        output_string.push_str(string_response);
    } else {
        output_string.push_str("-1");
    }
    output_string.push_str("\r\n");
    output_string.to_string()
}

fn convert_string_to_simple_string(string_response: &str, resp_char: char) -> String {
    let mut output_string = String::new();
    output_string.push(resp_char);
    output_string.push_str(string_response);
    output_string.push_str("\r\n");
    output_string.to_string()
}

fn convert_array<'a>(_split_resp_input: &'a [&'a str], ind: &'a mut usize) -> &'a str {
    *ind += 1;
    ""
    //     match split_resp_input[*ind].chars().nth(1) {
    //         Some(ch) => match ch.to_digit(10) {
    //             Some(len_of_arr) => {
    //
    //             }
    //             None => panic!("Wrong Pattern"),
    //         },
    //         None => panic!("Wrong Pattern"),
    //     }
}

fn convert_bulk_string<'a>(split_resp_input: &'a [&'a str], ind: &'a mut usize) -> &'a str {
    *ind += 1;
    split_resp_input[*ind]
}

fn convert_simple_string<'a>(split_resp_input: &'a [&'a str], ind: &'a mut usize) -> &'a str {
    *ind += 1;
    split_resp_input[*ind]
}
