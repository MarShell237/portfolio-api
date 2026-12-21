use actix_multipart::form::{MultipartForm, tempfile::TempFile, text::Text};
use validator::{Validate, ValidationError, ValidationErrors};

use crate::dtos::requests::message_request::{MessageRequest, MessageRequestValidated};

#[derive(MultipartForm, Debug)]
pub struct MessageForm {
    pub name: Option<Text<String>>,
    pub attachment: Option<TempFile>,
    pub email: Option<Text<String>>,
    pub phone: Option<Text<String>>,
    pub subject: Option<Text<String>>,
    pub message: Option<Text<String>>,
}

impl MessageForm {
    pub fn validate_and_split(
        self,
    ) -> Result<(MessageRequestValidated, Option<TempFile>), actix_web_validator::Error> {
        let mut errors = ValidationErrors::new();
        if let Some(ref my_file) = self.attachment {
            if my_file.size > 20 * 1024 * 1024 {
                errors.add(
                    "attachment",
                    ValidationError::new("max")
                        .with_message("Le fichier joint ne peut pas dépasser 20 Mo.".into()),
                );
            }

            match my_file.file_name {
                Some(ref file_name) => {
                    let allowed_extensions = [
                        "jpg", "jpeg", "png", "gif", "doc", "docx", "pdf", "zip", "mp4",
                    ];
                    let extension = file_name
                        .rsplit_once('.')
                        .map(|(_, ext)| ext.to_lowercase())
                        .unwrap_or_default();
                    if !allowed_extensions.contains(&extension.as_str()) {
                        errors.add(
                            "attachment",
                            ValidationError::new("extension").with_message(
                                "Le fichier joint doit avoir l'extension (.jpg, .jpeg, .png, .gif, .pdf, .doc, .docx, .zip, .mp4)."
                                    .into(),
                            ),
                        );
                    }
                }
                None => {
                    errors.add(
                        "attachment",
                        ValidationError::new("extension")
                            .with_message("Le fichier joint est invalide".into()),
                    );
                }
            }
        }

        let message_request = MessageRequest {
            name: self.name.map(|t| t.into_inner()),
            email: self.email.map(|t| t.into_inner()),
            phone: self.phone.map(|t| t.into_inner()),
            subject: self.subject.map(|t| t.into_inner()),
            message: self.message.map(|t| t.into_inner()),
        };

        if let Err(mut val_errs) = message_request.validate() {
            for (field, err) in val_errs.errors_mut() {
                errors.errors_mut().insert(field.clone(), err.clone());
            }
        }

        if !errors.is_empty() {
            return Err(actix_web_validator::Error::Validate(errors));
        }

        Ok((
            MessageRequestValidated::from(message_request),
            self.attachment,
        ))
    }
}
