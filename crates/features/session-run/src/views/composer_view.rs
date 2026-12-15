use gpui::{
    Context, Div, Entity, EventEmitter, MouseDownEvent, Pixels, Point, SharedString, Stateful,
    Subscription, Window, div, prelude::*, px,
};
use skinnerbox_domain::agent::{AgentEffort, AgentModel, AgentPermissionMode, AgentRequest};
use skinnerbox_ui::components::button::{Button, ButtonShape, ButtonVariant};
use skinnerbox_ui::components::icon::IconName;
use skinnerbox_ui::components::menu::{Menu, MenuAlign};
use skinnerbox_ui::components::menu_item::MenuItem;
use skinnerbox_ui::components::menu_trigger::MenuTrigger;
use skinnerbox_ui::components::text_input::{InputFrame, TextInput, TextInputEvent};
use skinnerbox_ui::semantic::{h_flex, region, v_flex};
use skinnerbox_ui::theme::{self, Tone};

/// The prompt to send, with the permission mode, model and effort chosen for it. The chat
/// view fills in the session and working directory.
pub enum ComposerEvent {
    Submitted(AgentRequest),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ComposerMenu {
    Permission,
    Model,
}

/// The box at the bottom of a session: the prompt, the permission mode on the left,
/// model and effort on the right, and the round send button.
pub struct ComposerView {
    input: Entity<TextInput>,
    permission_mode: AgentPermissionMode,
    model: AgentModel,
    effort: AgentEffort,
    open_menu: Option<ComposerMenu>,
    /// The menu a mouse press just closed, and where. Pressing that menu's own trigger
    /// closes it first, so the trigger must not open it again for the same press.
    dismissed_by: Option<(ComposerMenu, Point<Pixels>)>,
    is_running: bool,
    _input_subscription: Subscription,
}

impl EventEmitter<ComposerEvent> for ComposerView {}

impl ComposerView {
    pub fn new(placeholder: SharedString, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| TextInput::new(placeholder, cx).frame(InputFrame::Bare));
        let input_subscription = cx.subscribe_in(&input, window, |this, _, event, window, cx| {
            let TextInputEvent::Submitted(_) = event;
            this.submit(window, cx);
        });
        Self {
            input,
            permission_mode: AgentPermissionMode::default(),
            model: AgentModel::default(),
            effort: AgentEffort::default(),
            open_menu: None,
            dismissed_by: None,
            is_running: false,
            _input_subscription: input_subscription,
        }
    }

    /// While a turn runs the send button is off; the prompt can still be written.
    /// Starts the box on this model and effort, as chosen where the task was made.
    pub fn use_agent(&mut self, model: AgentModel, effort: AgentEffort, cx: &mut Context<Self>) {
        self.model = model;
        self.effort = effort;
        cx.notify();
    }

    pub fn set_running(&mut self, is_running: bool, cx: &mut Context<Self>) {
        self.is_running = is_running;
        cx.notify();
    }

    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let prompt = self.input.read(cx).text().trim().to_owned();
        if prompt.is_empty() || self.is_running {
            return;
        }
        self.input.update(cx, |input, cx| input.clear(window, cx));
        cx.emit(ComposerEvent::Submitted(AgentRequest {
            prompt,
            permission_mode: self.permission_mode,
            model: self.model,
            effort: self.effort,
            ..AgentRequest::default()
        }));
    }

    fn toggle_menu(&mut self, menu: ComposerMenu, event: &MouseDownEvent, cx: &mut Context<Self>) {
        cx.stop_propagation();
        let is_closing_press = self.dismissed_by.take() == Some((menu, event.position));
        self.open_menu = if is_closing_press { None } else { Some(menu) };
        cx.notify();
    }

    fn dismiss_menu(&mut self, event: &MouseDownEvent, cx: &mut Context<Self>) {
        let Some(menu) = self.open_menu.take() else {
            return;
        };
        self.dismissed_by = Some((menu, event.position));
        cx.notify();
    }

    fn choose_permission_mode(&mut self, mode: AgentPermissionMode, cx: &mut Context<Self>) {
        self.permission_mode = mode;
        self.open_menu = None;
        cx.notify();
    }

    fn choose_model(&mut self, model: AgentModel, cx: &mut Context<Self>) {
        self.model = model;
        self.open_menu = None;
        cx.notify();
    }

    /// Keeps the menu open: effort is picked after, or instead of, the model.
    fn choose_effort(&mut self, effort: AgentEffort, cx: &mut Context<Self>) {
        self.effort = effort;
        cx.notify();
    }

    fn model_label(&self) -> String {
        match self.effort {
            AgentEffort::Default => self.model.label().to_owned(),
            AgentEffort::Low
            | AgentEffort::Medium
            | AgentEffort::High
            | AgentEffort::ExtraHigh
            | AgentEffort::Max => format!("{} {}", self.model.label(), self.effort.label()),
        }
    }
}

fn permission_icon(mode: AgentPermissionMode) -> IconName {
    match mode {
        AgentPermissionMode::Manual => IconName::Hand,
        AgentPermissionMode::AcceptEdits => IconName::FilePen,
        AgentPermissionMode::Auto => IconName::ShieldCheck,
        AgentPermissionMode::BypassPermissions => IconName::ShieldAlert,
    }
}

fn permission_tone(mode: AgentPermissionMode) -> Tone {
    if mode.is_unguarded() {
        Tone::Warning
    } else {
        Tone::Neutral
    }
}

impl ComposerView {
    fn render_permission_menu(&self, cx: &mut Context<Self>) -> Div {
        let mode = self.permission_mode;
        let is_open = self.open_menu == Some(ComposerMenu::Permission);
        let items = AgentPermissionMode::ALL.map(|option| {
            MenuItem::new(SharedString::from(option.cli_value()), option.label())
                .icon(permission_icon(option))
                .tone(permission_tone(option))
                .description(option.description())
                .selected(option == mode)
                .on_select(cx.listener(move |this, _, _, cx| {
                    this.choose_permission_mode(option, cx);
                }))
        });
        let menu = Menu::new("permission-menu", "권한 모드")
            .items(items)
            .on_dismiss(cx.listener(|this, event, _, cx| this.dismiss_menu(event, cx)));

        div()
            .relative()
            .child(
                MenuTrigger::new("permission-trigger", mode.label())
                    .icon(permission_icon(mode))
                    .tone(permission_tone(mode))
                    .open(is_open)
                    .on_press(cx.listener(|this, event, _, cx| {
                        this.toggle_menu(ComposerMenu::Permission, event, cx);
                    })),
            )
            .when(is_open, |this| {
                this.child(div().absolute().top_0().left_0().child(menu))
            })
    }

    fn render_model_menu(&self, cx: &mut Context<Self>) -> Div {
        let model = self.model;
        let is_open = self.open_menu == Some(ComposerMenu::Model);
        let items = AgentModel::ALL.map(|option| {
            MenuItem::new(SharedString::from(option.label()), option.label())
                .description(option.description())
                .selected(option == model)
                .on_select(cx.listener(move |this, _, _, cx| this.choose_model(option, cx)))
        });
        let menu = Menu::new("model-menu", "모델")
            .align(MenuAlign::End)
            .items(items)
            .footer(self.render_effort_row(cx))
            .on_dismiss(cx.listener(|this, event, _, cx| this.dismiss_menu(event, cx)));

        div()
            .relative()
            .child(
                MenuTrigger::new("model-trigger", self.model_label())
                    .open(is_open)
                    .on_press(cx.listener(|this, event, _, cx| {
                        this.toggle_menu(ComposerMenu::Model, event, cx);
                    })),
            )
            .when(is_open, |this| {
                this.child(div().absolute().top_0().right_0().child(menu))
            })
    }

    fn render_effort_row(&self, cx: &mut Context<Self>) -> Div {
        let segments = AgentEffort::ALL.map(|effort| {
            let is_selected = effort == self.effort;
            div()
                .id(SharedString::from(format!("effort-{}", effort.label())))
                .flex()
                .flex_1()
                .items_center()
                .justify_center()
                .h_7()
                .rounded_md()
                .text_xs()
                .text_color(theme::text_muted())
                .cursor_pointer()
                .when(is_selected, |this| {
                    this.bg(theme::ring())
                        .text_color(theme::text())
                        .font_weight(gpui::FontWeight::MEDIUM)
                })
                .hover(|style| style.bg(theme::ring()))
                .on_click(cx.listener(move |this, _, _, cx| this.choose_effort(effort, cx)))
                .child(effort.label())
        });
        v_flex()
            .gap_1()
            .px_1()
            .pb_0p5()
            .child(
                div()
                    .px_1p5()
                    .text_xs()
                    .text_color(theme::text_muted())
                    .child("추론 수준"),
            )
            .child(h_flex().gap_0p5().children(segments))
    }

    fn render_toolbar(&self, cx: &mut Context<Self>) -> Div {
        h_flex()
            .gap_1()
            .child(self.render_permission_menu(cx))
            .child(div().flex_1())
            .child(self.render_model_menu(cx))
            .child(
                Button::new("send-message", "보내기")
                    .icon(IconName::ArrowUp)
                    .variant(ButtonVariant::Primary)
                    .shape(ButtonShape::Circle)
                    .disabled(self.is_running)
                    .on_click(cx.listener(|this, _, window, cx| this.submit(window, cx))),
            )
    }
}

impl Render for ComposerView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mode = self.permission_mode;
        let note_color = if mode.is_unguarded() {
            theme::tone_color(Tone::Warning)
        } else {
            theme::text_subtle()
        };
        let composer: Stateful<Div> = region("session-composer", "메시지 보내기");
        composer
            .gap_1p5()
            .child(
                v_flex()
                    .gap_1()
                    .pt_1()
                    .pb_2()
                    .pl_3()
                    .pr_2()
                    .border_1()
                    .border_color(theme::border())
                    .rounded(px(16.))
                    .bg(theme::surface())
                    .child(self.input.clone())
                    .child(self.render_toolbar(cx)),
            )
            .child(
                div()
                    .px_1()
                    .text_xs()
                    .text_color(note_color)
                    .child(mode.description()),
            )
    }
}
