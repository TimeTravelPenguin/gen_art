use nannou::prelude::{App, Draw, Frame, Update};

pub trait Renderable {
    fn render(&self, draw: &Draw);
}

pub trait ProjectModel {
    fn model(app: &App) -> Self
    where
        Self: Sized;
    fn update(&mut self, app: &App, update: Update);
    fn view(&self, app: &App, frame: Frame);
}

impl<T: ProjectModel> ProjectModel for Box<T> {
    fn model(app: &App) -> Self {
        Box::new(T::model(app))
    }

    fn update(&mut self, app: &App, update: Update) {
        (**self).update(app, update);
    }

    fn view(&self, app: &App, frame: Frame) {
        (**self).view(app, frame);
    }
}

pub trait Project {
    type Model: ProjectModel;

    fn update(app: &App, model: &mut Self::Model, update: Update);
    fn view(app: &App, model: &Self::Model, frame: Frame);

    fn run()
    where
        Self::Model: 'static,
    {
        nannou::app(Self::Model::model)
            .update(Self::update)
            .simple_window(Self::view)
            .run();
    }
}

pub struct GenericProject<T: ProjectModel> {
    model: T,
}

impl<T: ProjectModel> GenericProject<T> {
    pub fn update(&mut self, app: &App, update: Update) {
        self.model.update(app, update);
    }

    pub fn view(&self, app: &App, frame: Frame) {
        self.model.view(app, frame);
    }
}

impl<T: ProjectModel> Project for GenericProject<T> {
    type Model = Box<T>;

    fn update(app: &App, model: &mut Self::Model, update: Update) {
        model.update(app, update);
    }

    fn view(app: &App, model: &Self::Model, frame: Frame) {
        model.view(app, frame);
    }
}
