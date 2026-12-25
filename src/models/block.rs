use crate::entities;
use serde::Serialize;

#[derive(Serialize)]
pub struct Block {
    pub id: i64,
    pub title: Option<String>,
    pub body: Option<String>,
    pub image: Option<String>,
    pub audio: Option<String>,
    pub answer: Option<String>,
}

impl From<entities::block::Model> for Block {
    fn from(block: entities::block::Model) -> Self {
        Self {
            id: block.id,
            title: block.title,
            body: block.body,
            image: block.image,
            audio: block.audio,
            answer: block.answer,
        }
    }
}

impl Block {
    pub fn from_vec(blocks: Vec<entities::block::Model>) -> Vec<Self> {
        let mut v = Vec::with_capacity(blocks.len());

        for block in blocks {
            v.push(block.into());
        }

        v
    }

    pub fn new() -> Self {
        Self {
            id: 0,
            title: None,
            body: None,
            image: None,
            audio: None,
            answer: None,
        }
    }

    pub fn title(mut self, title: String) -> Self {
        self.title = Some(title);
        self
    }

    pub fn body(mut self, body: String) -> Self {
        self.body = Some(body);
        self
    }

    pub fn image(mut self, image: String) -> Self {
        self.image = Some(image);
        self
    }

    pub fn audio(mut self, audio: String) -> Self {
        self.audio = Some(audio);
        self
    }

    pub fn answer(mut self, answer: String) -> Self {
        self.answer = Some(answer);
        self
    }
}
