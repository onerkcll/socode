//! The Git tool window: a tab of the project's dock, opened from the
//! footer's Git button, that shows the repository's log.
use crate::{code_shell::dock::DockPlacement, git_status::ProjectGit, theme::*};
use gpui::{App, Context, Entity, FocusHandle, Focusable, Role, Window, div, prelude::*, px};

pub(crate) struct GitToolWindow {
    git: Entity<ProjectGit>,
    /// The dock is tall and narrow: the columns are stacked.
    narrow: bool,
    focus: FocusHandle,
}

impl GitToolWindow {
    pub(crate) fn new(git: Entity<ProjectGit>, cx: &mut Context<Self>) -> Self {
        Self {
            git,
            narrow: false,
            focus: cx.focus_handle(),
        }
    }
    /// The dock moved or changed size.
    pub(crate) fn place(&mut self, placement: DockPlacement, cx: &mut Context<Self>) {
        if self.narrow != placement.narrow() {
            self.narrow = placement.narrow();
            cx.notify();
        }
    }
}

impl Focusable for GitToolWindow {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for GitToolWindow {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let root = &self.git.read(cx).root;
        let available = !root.is_empty() && root != "~";
        div()
            .id("git-tool-window")
            .debug_selector(|| "git-tool-window".into())
            .role(Role::Region)
            .aria_label("Git")
            .track_focus(&self.focus)
            .size_full()
            .min_w_0()
            .min_h_0()
            .flex()
            .when(self.narrow, |d| d.flex_col())
            .when(!available, |d| {
                d.child(
                    div()
                        .px_3()
                        .py_2()
                        .text_size(px(12.))
                        .text_color(content(0.45))
                        .child("No project folder"),
                )
            })
    }
}
