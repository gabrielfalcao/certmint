use std::cmp::{Ord, Ordering, PartialOrd};

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Oid(pub &'static str);
impl Oid
{
    pub fn into_parts(&self, length: usize) -> Vec<u32>
    {
        let mut value = self.to_vec();
        let mut index = value.len() - 1;
        while index < length
        {
            value.push(0);
            index += 1;
        }
        value
    }

    pub fn len(&self) -> usize
    {
        self.0.split('.').count()
    }

    pub fn to_vec(&self) -> Vec<u32>
    {
        let mut result = Vec::<u32>::new();

        for (index, item) in self
            .0
            .split('.')
            .filter(|s| s.len() > 0)
            .map(|s| u32::from_str_radix(s, 10))
            .enumerate()
        {
            match item
            {
                Ok(num) =>
                {
                    result.push(num);
                },
                Err(error) =>
                {
                    eprintln!(
                        "failed to split #{index} item in {value}",
                        value = self.0
                    );
                    continue;
                },
            }
        }
        result
    }
}
#[rustfmt::skip]
impl PartialOrd for Oid
{
    fn partial_cmp(&self, other: &Oid) -> Option<Ordering>
    {
        let self_vals = self.to_vec();
        let other_vals = other.to_vec();
        self_vals.partial_cmp(&other_vals)
        // let length = std::cmp::max(self_vals.len(), other_vals.len());
        // let mut index = 0;
        // let mut result = Ordering::Equal;

        // while index < length {
        //     let sval = if index < self_vals.len() { self_vals[index] } else {0};
        //     let oval = if index < other_vals.len() { other_vals[index] } else {0};
        //     result = if sval < oval {
        //         Ordering::Less
        //     } else if sval > oval {
        //         Ordering::Greater
        //     } else {
        //         Ordering::Equal
        //     };
        //     index+=1;
        // }
        // Some(result)
    }
}
impl Ord for Oid
{
    fn cmp(&self, other: &Self) -> Ordering
    {
        let self_len = self.len();
        let other_len = other.len();
        let length = std::cmp::max(self_len, other_len);
        let self_vals = self.into_parts(length);
        let other_vals = other.into_parts(length);
        self_vals.cmp(&other_vals)

        // let mut index = 0;
        // let mut result = Ordering::Equal;
        // while index < length
        // {
        //     let sval = if index < self_vals.len()
        //     {
        //         self_vals[index]
        //     }
        //     else
        //     {
        //         0
        //     };
        //     let oval = if index < other_vals.len()
        //     {
        //         other_vals[index]
        //     }
        //     else
        //     {
        //         0
        //     };
        //     result = if sval < oval
        //     {
        //         Ordering::Less
        //     }
        //     else if sval > oval
        //     {
        //         Ordering::Greater
        //     }
        //     else
        //     {
        //         Ordering::Equal
        //     };
        //     index += 1;
        // }
        // result
    }
}
impl std::fmt::Display for Oid
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
    {
        write!(f, "{}", self.0)
    }
}
impl std::fmt::Debug for Oid
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
    {
        write!(f, "Oid(\"{}\")", self.0)
    }
}

#[cfg(test)]
mod tests
{
    use k9::assert_equal;

    use super::Oid;
    use crate::{Error, Result};

    #[test]
    fn test_order() -> Result<()>
    {
        let basic_constraints = Oid("2.5.29.19");
        let crl_number = Oid("2.5.29.20");
        let crl_reason = Oid("2.5.29.21");
        let hold_instruction_code = Oid("2.5.29.23");
        let invalidity_date = Oid("2.5.29.24");
        let issuer_alt_name = Oid("2.5.29.18");
        let key_usage = Oid("2.5.29.15");
        let private_key_usage_period = Oid("2.5.29.16");
        let subject_alt_name = Oid("2.5.29.17");
        let subject_directory_attributes = Oid("2.5.29.9");
        let subject_key_identifier = Oid("2.5.29.14");

        let input_oids = [
            basic_constraints,
            crl_number,
            crl_reason,
            hold_instruction_code,
            invalidity_date,
            issuer_alt_name,
            key_usage,
            private_key_usage_period,
            subject_alt_name,
            subject_directory_attributes,
            subject_key_identifier,
        ];
        let mut sorted_oids = input_oids.to_vec();
        sorted_oids.sort();

        assert_equal!(
            sorted_oids,
            [
                Oid("2.5.29.9"),
                Oid("2.5.29.14"),
                Oid("2.5.29.15"),
                Oid("2.5.29.16"),
                Oid("2.5.29.17"),
                Oid("2.5.29.18"),
                Oid("2.5.29.19"),
                Oid("2.5.29.20"),
                Oid("2.5.29.21"),
                Oid("2.5.29.23"),
                Oid("2.5.29.24"),
            ]
            .to_vec()
        );
        Ok(())
    }
}
