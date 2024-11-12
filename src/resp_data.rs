#[derive(Debug)]
pub enum RespDataType {
    SimpleString,
    BulkString,
    Arrays,
    Unknown,
}

impl From<char> for RespDataType {
    fn from(s: char) -> Self {
        match s {
            '+' => RespDataType::SimpleString,
            '$' => RespDataType::BulkString,
            '*' => RespDataType::Arrays,
            _ => RespDataType::Unknown,
        }
    }
}

impl From<RespDataType> for char {
    fn from(resp_data_type: RespDataType) -> char {
        match resp_data_type {
            RespDataType::SimpleString => '+',
            RespDataType::BulkString => '$',
            RespDataType::Arrays => '*',
            _ => '_',
        }
    }
}
