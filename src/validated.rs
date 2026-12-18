// Each type owns its canonical text and exposes the same checked constructors.
macro_rules! validated_type {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Clone, PartialEq, Eq, Hash)]
        pub struct $name(String);

        impl $name {
            /// Returns whether the input passes this identifier's structural checks.
            #[must_use]
            pub fn is_valid(input: &str) -> bool {
                Self::validate(input).is_ok()
            }

            /// Returns whether the input passes checks under the selected policy.
            #[must_use]
            pub fn is_valid_with(input: &str, policy: crate::ValidationPolicy) -> bool {
                Self::validate_with(input, policy).is_ok()
            }

            /// Validates the input and returns a typed canonical identifier.
            ///
            /// # Errors
            ///
            /// Returns a structured error if the input fails normalization or validation.
            pub fn validate(input: &str) -> Result<Self, crate::ValidationError> {
                Self::validate_with(input, crate::ValidationPolicy::default())
            }

            /// Validates and canonicalizes under the selected policy.
            ///
            /// # Errors
            ///
            /// Returns a structured error if the input fails validation or the policy.
            pub fn validate_with(
                input: &str,
                policy: crate::ValidationPolicy,
            ) -> Result<Self, crate::ValidationError> {
                normalize(input, policy).map(Self)
            }

            /// Returns the canonical text after validating the input.
            ///
            /// # Errors
            ///
            /// Returns a structured error if the input fails normalization or validation.
            pub fn normalize(input: &str) -> Result<String, crate::ValidationError> {
                Self::normalize_with(input, crate::ValidationPolicy::default())
            }

            /// Returns canonical text after validating under the selected policy.
            ///
            /// # Errors
            ///
            /// Returns a structured error if the input fails validation or the policy.
            pub fn normalize_with(
                input: &str,
                policy: crate::ValidationPolicy,
            ) -> Result<String, crate::ValidationError> {
                normalize(input, policy)
            }

            /// Borrows the canonical text, which may contain sensitive data.
            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }

            /// Takes ownership of the canonical text, which may contain sensitive data.
            #[must_use]
            pub fn into_string(self) -> String {
                self.0
            }
        }

        impl std::str::FromStr for $name {
            type Err = crate::ValidationError;

            fn from_str(input: &str) -> Result<Self, Self::Err> {
                Self::validate(input)
            }
        }

        impl TryFrom<&str> for $name {
            type Error = crate::ValidationError;

            fn try_from(input: &str) -> Result<Self, Self::Error> {
                Self::validate(input)
            }
        }

        impl std::fmt::Debug for $name {
            fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str(concat!(stringify!($name), "(<redacted>)"))
            }
        }
    };
}

pub(crate) use validated_type;
