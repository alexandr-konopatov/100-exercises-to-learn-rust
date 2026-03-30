#[derive(thiserror::Error, Debug)]
pub enum TicketErrors {
    #[error("The description cannot be longer than 500 bytes")]
    DescriptionTooLong,
    #[error("The description cannot be empty")]
    DescriptionEmpty,
    #[error("The status is invalid")]
    StatusInvalid,
    #[error("The title cannot be longer than 50 bytes")]
    TitleTooLong,
    #[error("The title cannot be empty")]
    TitleEmpty,
}
