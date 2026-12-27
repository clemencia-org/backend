use crate::{entities, error};
use serde::Serialize;

#[derive(Serialize)]
pub struct Block {
    pub id: i64,
    pub title: Option<String>,
    pub body: Option<String>,
    pub image: Option<String>,
    pub audio: Option<String>,
    pub answer: Option<String>,
    pub pool: Option<[String; 15]>,
    pub input: bool,
}

impl TryFrom<entities::block::Model> for Block {
    type Error = error::Code;

    fn try_from(block: entities::block::Model) -> Result<Self, Self::Error> {
        if block.pool.as_ref().is_some_and(|p| p.len() > 15) {
            return Err(error::Code::AnswerPoolTooLarge);
        }

        Ok(Self {
            id: block.id,
            title: block.title,
            body: block.body,
            image: block.image,
            audio: block.audio,
            answer: block.answer,
            pool: block
                .pool
                .map(<[String; 15]>::try_from)
                .transpose()
                .unwrap(),
            input: block.input,
        })
    }
}

impl Block {
    pub fn from_vec(blocks: Vec<entities::block::Model>) -> Result<Vec<Self>, error::Code> {
        let mut v = Vec::with_capacity(blocks.len());

        for block in blocks {
            v.push(block.try_into()?);
        }

        Ok(v)
    }

    pub fn new() -> Self {
        Self {
            id: 0,
            title: None,
            body: None,
            image: None,
            audio: None,
            answer: None,
            pool: None,
            input: false,
        }
    }

    pub fn title(mut self, title: &String) -> Self {
        self.title = Some(title.to_string());
        self
    }

    pub fn body(mut self, body: &String) -> Self {
        self.body = Some(body.to_string());
        self
    }

    pub fn image(mut self, image: &String) -> Self {
        self.image = Some(image.to_string());
        self
    }

    pub fn audio(mut self, audio: &String) -> Self {
        self.audio = Some(audio.to_string());
        self
    }

    pub fn answer(mut self, answer: &String) -> Self {
        self.answer = Some(answer.to_string());
        self
    }

    pub fn pool(mut self, pool: [String; 15]) -> Self {
        self.pool = Some(pool);
        self
    }

    pub fn input(mut self, input: bool) -> Self {
        self.input = input;
        self
    }
}
