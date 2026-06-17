#[cfg(test)]
mod tests {
    use into_parts::IntoParts;
    use into_parts_derive::IntoParts;

    #[derive(Debug, IntoParts)]
    struct User {
        name: String,
        age: u32,
    }

    #[derive(Debug)]
    struct UserDto {
        name: String,
        age: u32,
    }

    impl From<User> for UserDto {
        fn from(value: User) -> Self {
            let (name, age) = value.into_parts();

            Self { name, age }
        }
    }

    #[test]
    fn test_derive_into_parts() {
        let user = User {
            name: "John".to_string(),
            age: 30,
        };
        let dto: UserDto = user.into();

        assert_eq!(dto.name, "John");
        assert_eq!(dto.age, 30);
    }
}
