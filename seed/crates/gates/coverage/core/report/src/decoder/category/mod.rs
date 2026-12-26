use stack_domain_driven_design_core::layer::{DomainLayer, Layer};
use stack_domain_driven_design_core::value_object::ValueObject;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum Category {
    Input,
    Syntax,
    Data,
    End,
}

impl Layer for Category {
    type Layer = DomainLayer;
}

impl ValueObject for Category {}

impl fmt::Display for Category {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Input => write!(formatter, "its input"),
            Self::Syntax => write!(formatter, "its syntax"),
            Self::Data => write!(formatter, "its data"),
            Self::End => write!(formatter, "its end"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_category_names_the_text_part_that_goes_wrong() {
        let input = Category::Input;
        let syntax = Category::Syntax;
        let data = Category::Data;
        let end_category = Category::End;

        let input_text = input.to_string();
        let syntax_text = syntax.to_string();
        let data_text = data.to_string();
        let end_text = end_category.to_string();

        assert_eq!(input_text, "its input");
        assert_eq!(syntax_text, "its syntax");
        assert_eq!(data_text, "its data");
        assert_eq!(end_text, "its end");
    }
}
