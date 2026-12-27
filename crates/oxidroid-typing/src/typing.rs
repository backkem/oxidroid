//! The field that nobody sees, and who listens to it.

use std::ops::Range;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError, Weak};
use std::time::{Duration, Instant};

use oxidroid_framework::android::app::Activity;
use oxidroid_framework::android::content::{ClipData, ClipboardManager, Context};
use oxidroid_framework::android::text::{
    Editable, InputType, SpanWatcher, SpanWatcherImpl, SpanWatcherRust, Spannable, Spanned,
    TextWatcherImpl, TextWatcherRust,
};
use oxidroid_framework::android::view::inputmethod::{BaseInputConnection, EditorInfo};
use oxidroid_framework::android::view::{
    ActionMode, ActionModeCallbackImpl, ActionModeCallbackRust, HapticFeedbackConstants, KeyEvent,
    Menu, MenuItem, View, ViewConfiguration, ViewGroup, ViewGroupLayoutParams,
    ViewOnApplyWindowInsetsListenerRust, WindowInsets, WindowInsetsType,
};
use oxidroid_framework::android::widget::{EditText, TextViewOnEditorActionListenerRust};
use oxidroid_framework::java::lang::{CharSequence, RunnableRust};
use oxidroid_jni::{Env, Error, Global, JString, Local, Object, up};

use crate::bubble::{SELECT_ALL, offered};
use crate::{Enter, Field, Heard, Kind, Stands};

/// A field of Android's in an activity's window, and the keyboard with it. To be [closed](Typing::close).
pub struct Typing(Arc<Inner>);

struct Inner {
    field: Global<EditText>,
    /// Lies where the caret is drawn and shows nothing: what the bubble comes beside, and follows.
    caret: Global<View>,
    bubble: Mutex<Option<Global<ActionMode>>>,
    clipboard: Global<ClipboardManager>,
    hears: Box<dyn Fn(Heard) + Send + Sync>,
    /// Set in the text again with each new text, whose marks go with the old.
    watcher: OnceLock<Global<SpanWatcher>>,
    is: Mutex<Option<Field>>,
    /// The app sets it: nobody is told.
    ours: AtomicBool,
    /// It will be told what stands there.
    told: AtomicBool,
    seen: AtomicBool,
    covers: AtomicU32,
}

impl Typing {
    /// A field that nothing is written in yet. `hears` is called on the main thread, and calls nothing here.
    ///
    /// # Errors
    /// Java's.
    pub fn new<'l>(
        env: &mut Env<'l>,
        activity: &Activity,
        hears: impl Fn(Heard) + Send + Sync + 'static,
    ) -> Result<Self, Error<'l>> {
        let context: &Context = activity;
        let field = EditText::new(env, Some(context))?;
        // It is the app's to keep, and no password manager's to fill in where nobody would see it.
        field.set_save_enabled(env, false)?;
        field.set_important_for_autofill(env, View::IMPORTANT_FOR_AUTOFILL_NO)?;
        let caret = View::new(env, Some(context))?;
        let clipboard = clipboard(env, activity)?;
        let inner = Arc::new(Inner {
            field: Global::new(env, &*field)?,
            caret: Global::new(env, &*caret)?,
            bubble: Mutex::new(None),
            clipboard: Global::new(env, &*clipboard)?,
            hears: Box::new(hears),
            watcher: OnceLock::new(),
            is: Mutex::new(None),
            ours: AtomicBool::new(false),
            told: AtomicBool::new(false),
            seen: AtomicBool::new(false),
            covers: AtomicU32::new(0),
        });
        // The field has them for as long as it lives, and they have it only while the app does.
        let watcher = SpanWatcherRust::new(env, Watches(Arc::downgrade(&inner)))?;
        let _ = inner.watcher.set(Global::new(env, &*watcher)?);
        let watcher = TextWatcherRust::new(env, Watches(Arc::downgrade(&inner)))?;
        field.add_text_changed_listener(env, Some(&watcher))?;
        let its = Arc::downgrade(&inner);
        let enters = TextViewOnEditorActionListenerRust::from_fn(env, move |env, _, _, key| {
            its.upgrade().map_or(Ok(false), |its| its.enters(env, key))
        })?;
        field.set_on_editor_action_listener(env, Some(&enters))?;
        let its = Arc::downgrade(&inner);
        let insets =
            ViewOnApplyWindowInsetsListenerRust::from_fn(env, move |env, view, insets| {
                if let (Some(its), Some(insets)) = (its.upgrade(), insets) {
                    its.covered(env, insets)?;
                }
                let on = match view {
                    Some(view) => view.on_apply_window_insets(env, insets)?,
                    None => None,
                };
                on.ok_or_else(|| Error::Null("View.onApplyWindowInsets".into()))
            })?;
        field.set_on_apply_window_insets_listener(env, Some(&insets))?;
        // Wide, as each line of a text is broken to fit it; seen by nobody, and no finger is to find it.
        let size = ViewGroupLayoutParams::new(env, ViewGroupLayoutParams::MATCH_PARENT, 1)?;
        let view: &View = &field;
        activity.add_content_view(env, Some(view), Some(&size))?;
        let size = ViewGroupLayoutParams::new(env, 1, 1)?;
        activity.add_content_view(env, Some(&caret), Some(&size))?;
        Ok(Self(inner))
    }

    /// It is written here from now on, and this stands there: the keyboard comes, if one is needed. To be called again
    /// when any of it is another.
    ///
    /// # Errors
    /// Java's.
    pub fn write<'l>(
        &self,
        env: &mut Env<'l>,
        activity: &Activity,
        field: &Field,
        text: &str,
        selected: Range<u32>,
    ) -> Result<(), Error<'l>> {
        self.0.ours.store(true, Ordering::Release);
        let set = self.0.set(env, field, text, selected);
        self.0.ours.store(false, Ordering::Release);
        set?;
        // After what is being done now: a field that is new gets the focus once it lies in the window.
        let its = Arc::downgrade(&self.0);
        let activity = Global::new(env, activity)?;
        let shows = RunnableRust::from_fn(env, move |env| {
            let Some(its) = its.upgrade() else {
                return Ok(());
            };
            its.field.request_focus(env)?;
            keyboard(env, &activity, true)
        })?;
        self.0.field.post(env, Some(&shows))?;
        Ok(())
    }

    /// What stands there now. If something was still to be told, this is it, and it is not told again.
    ///
    /// # Errors
    /// Java's.
    pub fn stands<'l>(&self, env: &mut Env<'l>) -> Result<Stands, Error<'l>> {
        self.0.told.store(false, Ordering::Release);
        self.0.stands(env)
    }

    /// Puts what is on the clipboard in the place of what is chosen; that is told as what a keyboard does.
    ///
    /// # Errors
    /// Java's.
    pub fn paste<'l>(&self, env: &mut Env<'l>, activity: &Activity) -> Result<(), Error<'l>> {
        let clip = clipboard(env, activity)?.get_primary_clip(env)?;
        let Some(clip) = clip else { return Ok(()) };
        if clip.get_item_count(env)? < 1 {
            return Ok(());
        }
        let Some(item) = clip.get_item_at(env, 0)? else {
            return Ok(());
        };
        let Some(text) = item.get_text(env)? else {
            return Ok(());
        };
        let chosen = self.0.stands(env)?.selected;
        let stands = self.0.field.get_text(env)?;
        let stands = stands.ok_or_else(|| Error::Null("EditText.getText".into()))?;
        let Some(stands) = env.cast::<Editable, CharSequence>(&stands)? else {
            return Ok(());
        };
        // As text alone, without what the other app had it look like.
        let object: &Object = up(&*text);
        let Some(plain) = object.to_string(env)? else {
            return Ok(());
        };
        let (start, end) = (chosen.start.cast_signed(), chosen.end.cast_signed());
        stands.replace(env, start, end, Some(up(&*plain)))?;
        Ok(())
    }

    /// A finger came down on the text `since` then. If it stays there for as long as Android calls a long press, which
    /// `still` is asked at its end, Android's bubble comes beside the caret with what there is to do: Cut, Copy, Paste,
    /// Select all. It goes by itself once one of them was pressed or the text is another.
    ///
    /// # Errors
    /// Java's.
    pub fn pressed<'l>(
        &self,
        env: &mut Env<'l>,
        since: Instant,
        still: impl Fn() -> bool + Send + Sync + 'static,
    ) -> Result<(), Error<'l>> {
        let long = u64::try_from(ViewConfiguration::get_long_press_timeout(env)?).unwrap_or(0);
        let left = Duration::from_millis(long).saturating_sub(since.elapsed());
        let its = Arc::downgrade(&self.0);
        let offers = RunnableRust::from_fn(env, move |env| match its.upgrade() {
            Some(its) if still() => its.offers(env),
            _ => Ok(()),
        })?;
        let left = i64::try_from(left.as_millis()).unwrap_or(0);
        self.0.field.post_delayed(env, Some(&offers), left)?;
        Ok(())
    }

    /// The bubble goes, if it is there.
    ///
    /// # Errors
    /// Java's.
    pub fn withdraw<'l>(&self, env: &mut Env<'l>) -> Result<(), Error<'l>> {
        self.0.withdraw(env)
    }

    /// Nothing is written here any more: the keyboard goes, and the field.
    ///
    /// # Errors
    /// Java's.
    pub fn close<'l>(self, env: &mut Env<'l>, activity: &Activity) -> Result<(), Error<'l>> {
        keyboard(env, activity, false)?;
        self.0.ours.store(true, Ordering::Release);
        self.0.withdraw(env)?;
        for view in [&*self.0.field as &View, &*self.0.caret] {
            if let Some(parent) = view.get_parent(env)?
                && let Some(group) = env.cast::<ViewGroup, _>(&*parent)?
            {
                group.remove_view(env, Some(view))?;
            }
        }
        // It hears no more of the keyboard, which is on its way out.
        if self.0.covers.swap(0, Ordering::AcqRel) > 0 {
            (self.0.hears)(Heard::Covers(0));
        }
        Ok(())
    }
}

impl std::fmt::Debug for Typing {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Typing").field(&*self.0.is()).finish()
    }
}

/// Puts `text` on the clipboard, where Android calls it `label`.
///
/// # Errors
/// Java's.
pub fn copy<'l>(
    env: &mut Env<'l>,
    activity: &Activity,
    label: &str,
    text: &str,
) -> Result<(), Error<'l>> {
    let (label, text) = (JString::new(env, label)?, JString::new(env, text)?);
    let clip = ClipData::new_plain_text(env, Some(up(&*label)), Some(up(&*text)))?;
    let clip = clip.ok_or_else(|| Error::Null("ClipData.newPlainText".into()))?;
    clipboard(env, activity)?.set_primary_clip(env, &clip)
}

fn clipboard<'l>(
    env: &mut Env<'l>,
    activity: &Activity,
) -> Result<Local<'l, ClipboardManager>, Error<'l>> {
    let context: &Context = activity;
    let clipboard = context.get_system_service_class::<ClipboardManager>(env)?;
    clipboard.ok_or_else(|| Error::Null("the clipboard".into()))
}

/// Has the keyboard come, or go.
fn keyboard<'l>(env: &mut Env<'l>, activity: &Activity, comes: bool) -> Result<(), Error<'l>> {
    let Some(window) = activity.get_window(env)? else {
        return Ok(());
    };
    let Some(controller) = window.get_insets_controller(env)? else {
        return Ok(());
    };
    let ime = WindowInsetsType::ime(env)?;
    if comes {
        controller.show(env, ime)
    } else {
        controller.hide(env, ime)
    }
}

impl Inner {
    fn is(&self) -> MutexGuard<'_, Option<Field>> {
        self.is.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn bubble(&self) -> MutexGuard<'_, Option<Global<ActionMode>>> {
        self.bubble.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn set<'l>(
        &self,
        env: &mut Env<'l>,
        field: &Field,
        text: &str,
        selected: Range<u32>,
    ) -> Result<(), Error<'l>> {
        let was = self.is().replace(field.clone());
        let its = &self.field;
        let [left, top, ..] = field.caret;
        for view in [&**its as &View, &*self.caret] {
            view.set_x(env, left as f32)?;
            view.set_y(env, top as f32)?;
        }
        let size = |[left, top, right, bottom]: [i32; 4]| (right - left, bottom - top);
        let (wide, high) = size(field.caret);
        if was.as_ref().map(|field| size(field.caret)) != Some((wide, high)) {
            // Those it has: of another kind the window's layout would fail.
            if let Some(lies) = self.caret.get_layout_params(env)? {
                lies.set_width_field(env, wide.max(1))?;
                lies.set_height_field(env, high.max(1))?;
                self.caret.set_layout_params(env, Some(&lies))?;
            }
        }
        let label = |field: &Field| field.label.clone();
        if was.as_ref().map(label).as_ref() != Some(&field.label) {
            let label = JString::new(env, &field.label)?;
            its.set_content_description(env, Some(up(&*label)))?;
        }
        // A keyboard begins anew with each of these, so they are said only when they are others.
        let wants = |field: &Field| (input_type(field), ime_options(field));
        if was.as_ref().map(wants) != Some(wants(field)) {
            let (kind, options) = wants(field);
            its.set_ime_options(env, options)?;
            its.set_input_type(env, kind)?;
        }
        let most = i32::try_from(text.encode_utf16().count()).unwrap_or(i32::MAX);
        let stands = self.stands(env)?;
        let fresh = was.is_none();
        if fresh || stands.text != text {
            let text = JString::new(env, text)?;
            its.set_text(env, Some(up(&*text)))?;
            self.watch(env, most)?;
        }
        if fresh || stands.text != text || stands.selected != selected {
            let at = |place: u32| i32::try_from(place).unwrap_or(most).min(most);
            its.set_selection(env, at(selected.start), at(selected.end))?;
            self.offers_other(env)?;
        }
        Ok(())
    }

    /// Has Android's bubble come.
    fn offers<'l>(self: &Arc<Self>, env: &mut Env<'l>) -> Result<(), Error<'l>> {
        self.withdraw(env)?;
        let offers = ActionModeCallbackRust::new(env, Offers(Arc::downgrade(self)))?;
        let floating = ActionMode::TYPE_FLOATING;
        let mode = self.caret.start_action_mode(env, Some(&offers), floating)?;
        let Some(mode) = mode else { return Ok(()) };
        let mode = Global::new(env, &*mode)?;
        *self.bubble() = Some(mode);
        // As under any long press.
        self.field
            .perform_haptic_feedback(env, HapticFeedbackConstants::LONG_PRESS)?;
        Ok(())
    }

    /// What is chosen is another: the bubble, if it is there, offers what is to be done with that.
    fn offers_other<'l>(&self, env: &mut Env<'l>) -> Result<(), Error<'l>> {
        // Android asks back at once, so the lock is let go before.
        let mode = match &*self.bubble() {
            Some(mode) => Global::new(env, &**mode)?,
            None => return Ok(()),
        };
        mode.invalidate(env)
    }

    fn withdraw<'l>(&self, env: &mut Env<'l>) -> Result<(), Error<'l>> {
        let mode = self.bubble().take();
        mode.map_or(Ok(()), |mode| mode.finish(env))
    }

    /// What there is to do with what stands there now.
    fn offered<'l>(&self, env: &mut Env<'l>) -> Result<Vec<crate::bubble::Item>, Error<'l>> {
        let secret = self.is().as_ref().is_none_or(|field| field.secret);
        let clip = self.clipboard.has_primary_clip(env)?;
        Ok(offered(&self.stands(env)?, secret, clip))
    }

    /// Has the marks on the text that is there now be watched.
    fn watch<'l>(&self, env: &mut Env<'l>, long: i32) -> Result<(), Error<'l>> {
        let (Some(text), Some(watcher)) = (self.field.get_text(env)?, self.watcher.get()) else {
            return Ok(());
        };
        let Some(marks) = env.cast::<Spannable, CharSequence>(&text)? else {
            return Ok(());
        };
        let watcher: &SpanWatcher = watcher;
        let all = Spanned::SPAN_INCLUSIVE_INCLUSIVE;
        marks.set_span(env, Some(up(watcher)), 0, long, all)
    }

    fn stands<'l>(&self, env: &mut Env<'l>) -> Result<Stands, Error<'l>> {
        let Some(text) = self.field.get_text(env)? else {
            return Ok(Stands::default());
        };
        let place = |at: i32| u32::try_from(at).ok();
        let start = place(self.field.get_selection_start(env)?).unwrap_or(0);
        let end = place(self.field.get_selection_end(env)?).unwrap_or(start);
        let composing = match env.cast::<Spannable, CharSequence>(&text)? {
            Some(marks) => {
                let from = BaseInputConnection::get_composing_span_start(env, marks)?;
                let to = BaseInputConnection::get_composing_span_end(env, marks)?;
                place(from).zip(place(to))
            }
            None => None,
        };
        let object: &Object = up(&*text);
        let words = match object.to_string(env)? {
            Some(words) => words.to_rust(env)?,
            None => String::new(),
        };
        let range = |a: u32, b: u32| a.min(b)..a.max(b);
        Ok(Stands {
            text: words,
            selected: range(start, end),
            composing: composing
                .map(|(from, to)| range(from, to))
                .filter(|composing| !composing.is_empty()),
        })
    }

    /// Something of it is another: what stands there is told once all of this turn is done.
    fn changed<'l>(self: &Arc<Self>, env: &mut Env<'l>) -> Result<(), Error<'l>> {
        if self.ours.load(Ordering::Acquire) || self.told.swap(true, Ordering::AcqRel) {
            return Ok(());
        }
        let its = Arc::downgrade(self);
        let tells = RunnableRust::from_fn(env, move |env| {
            its.upgrade().map_or(Ok(()), |its| its.tells(env))
        })?;
        self.field.post(env, Some(&tells))?;
        Ok(())
    }

    /// Tells what stands there, if that is still to be told.
    fn tells<'l>(&self, env: &mut Env<'l>) -> Result<(), Error<'l>> {
        if self.told.swap(false, Ordering::AcqRel) {
            let stands = self.stands(env)?;
            (self.hears)(Heard::Stands(stands));
            self.offers_other(env)?;
        }
        Ok(())
    }

    /// Enter, of a keyboard on the screen or, with its key, of a real one: that is told when it goes down, and again
    /// when it comes up.
    fn enters<'l>(&self, env: &mut Env<'l>, key: Option<&KeyEvent>) -> Result<bool, Error<'l>> {
        if self.is().as_ref().is_none_or(|field| field.lines) {
            return Ok(false);
        }
        let up = match key {
            Some(key) => key.get_action(env)? != KeyEvent::ACTION_DOWN,
            None => false,
        };
        if !up {
            self.tells(env)?;
            (self.hears)(Heard::Entered);
        }
        Ok(true)
    }

    fn covered<'l>(&self, env: &mut Env<'l>, insets: &WindowInsets) -> Result<(), Error<'l>> {
        let ime = WindowInsetsType::ime(env)?;
        let seen = insets.is_visible(env, ime)?;
        let covers = match seen {
            true => insets.get_insets(env, ime)?.bottom_field(env)?,
            false => 0,
        };
        // That it was left first: what the app then draws elsewhere has no field any more.
        if self.seen.swap(seen, Ordering::AcqRel) && !seen {
            self.withdraw(env)?;
            self.tells(env)?;
            (self.hears)(Heard::Left);
        }
        let covers = u32::try_from(covers).unwrap_or(0);
        if self.covers.swap(covers, Ordering::AcqRel) != covers {
            (self.hears)(Heard::Covers(covers));
        }
        Ok(())
    }
}

/// Hears of the text, and of the marks on it: what is chosen, and what is composed.
struct Watches(Weak<Inner>);

impl Watches {
    fn changed<'l>(&self, env: &mut Env<'l>) -> Result<(), Error<'l>> {
        self.0.upgrade().map_or(Ok(()), |its| its.changed(env))
    }
}

impl TextWatcherImpl for Watches {
    fn before_text_changed<'l>(
        &self,
        _: &mut Env<'l>,
        _: &TextWatcherRust,
        _: Option<&CharSequence>,
        _: i32,
        _: i32,
        _: i32,
    ) -> Result<(), Error<'l>> {
        Ok(())
    }

    fn on_text_changed<'l>(
        &self,
        env: &mut Env<'l>,
        _: &TextWatcherRust,
        _: Option<&CharSequence>,
        _: i32,
        _: i32,
        _: i32,
    ) -> Result<(), Error<'l>> {
        if let Some(its) = self.0.upgrade() {
            its.withdraw(env)?;
        }
        self.changed(env)
    }

    fn after_text_changed<'l>(
        &self,
        _: &mut Env<'l>,
        _: &TextWatcherRust,
        _: Option<&Editable>,
    ) -> Result<(), Error<'l>> {
        Ok(())
    }
}

impl SpanWatcherImpl for Watches {
    fn on_span_added<'l>(
        &self,
        env: &mut Env<'l>,
        _: &SpanWatcherRust,
        _: Option<&Spannable>,
        _: Option<&Object>,
        _: i32,
        _: i32,
    ) -> Result<(), Error<'l>> {
        self.changed(env)
    }

    fn on_span_removed<'l>(
        &self,
        env: &mut Env<'l>,
        _: &SpanWatcherRust,
        _: Option<&Spannable>,
        _: Option<&Object>,
        _: i32,
        _: i32,
    ) -> Result<(), Error<'l>> {
        self.changed(env)
    }

    fn on_span_changed<'l>(
        &self,
        env: &mut Env<'l>,
        _: &SpanWatcherRust,
        _: Option<&Spannable>,
        _: Option<&Object>,
        _: i32,
        _: i32,
        _: i32,
        _: i32,
    ) -> Result<(), Error<'l>> {
        self.changed(env)
    }
}

/// Says what Android's bubble offers, and has it done as the field itself does it.
struct Offers(Weak<Inner>);

impl ActionModeCallbackImpl for Offers {
    fn on_create_action_mode<'l>(
        &self,
        env: &mut Env<'l>,
        _: &ActionModeCallbackRust,
        _: Option<&ActionMode>,
        _: Option<&Menu>,
    ) -> Result<bool, Error<'l>> {
        let Some(its) = self.0.upgrade() else {
            return Ok(false);
        };
        Ok(!its.offered(env)?.is_empty())
    }

    fn on_prepare_action_mode<'l>(
        &self,
        env: &mut Env<'l>,
        _: &ActionModeCallbackRust,
        _: Option<&ActionMode>,
        menu: Option<&Menu>,
    ) -> Result<bool, Error<'l>> {
        let (Some(its), Some(menu)) = (self.0.upgrade(), menu) else {
            return Ok(false);
        };
        menu.clear(env)?;
        for (at, item) in (0..).zip(its.offered(env)?) {
            menu.add(env, 0, item.id, at, item.words)?;
        }
        Ok(true)
    }

    fn on_action_item_clicked<'l>(
        &self,
        env: &mut Env<'l>,
        _: &ActionModeCallbackRust,
        _: Option<&ActionMode>,
        item: Option<&MenuItem>,
    ) -> Result<bool, Error<'l>> {
        let (Some(its), Some(item)) = (self.0.upgrade(), item) else {
            return Ok(false);
        };
        let id = item.get_item_id(env)?;
        let done = its.field.on_text_context_menu_item(env, id)?;
        // What was chosen by it is there to be cut or copied.
        if id != SELECT_ALL.id {
            its.withdraw(env)?;
        }
        Ok(done)
    }

    fn on_destroy_action_mode<'l>(
        &self,
        _: &mut Env<'l>,
        _: &ActionModeCallbackRust,
        _: Option<&ActionMode>,
    ) -> Result<(), Error<'l>> {
        if let Some(its) = self.0.upgrade() {
            *its.bubble() = None;
        }
        Ok(())
    }
}

fn input_type(field: &Field) -> i32 {
    match field.kind {
        Kind::Decimal | Kind::Digits => {
            let part = InputType::TYPE_NUMBER_FLAG_DECIMAL | InputType::TYPE_NUMBER_FLAG_SIGNED;
            let part = if field.kind == Kind::Decimal { part } else { 0 };
            let secret = InputType::TYPE_NUMBER_VARIATION_PASSWORD;
            InputType::TYPE_CLASS_NUMBER | part | if field.secret { secret } else { 0 }
        }
        Kind::Phone if !field.secret => InputType::TYPE_CLASS_PHONE,
        kind => {
            let kind = match kind {
                _ if field.secret => InputType::TYPE_TEXT_VARIATION_PASSWORD,
                Kind::Email => InputType::TYPE_TEXT_VARIATION_EMAIL_ADDRESS,
                Kind::Url => InputType::TYPE_TEXT_VARIATION_URI,
                _ => 0,
            };
            let helps = match field.corrected && !field.secret {
                true if kind == 0 => {
                    InputType::TYPE_TEXT_FLAG_AUTO_CORRECT | InputType::TYPE_TEXT_FLAG_CAP_SENTENCES
                }
                true => 0,
                false => InputType::TYPE_TEXT_FLAG_NO_SUGGESTIONS,
            };
            let lines = InputType::TYPE_TEXT_FLAG_MULTI_LINE;
            InputType::TYPE_CLASS_TEXT | kind | helps | if field.lines { lines } else { 0 }
        }
    }
}

fn ime_options(field: &Field) -> i32 {
    let enter = match field.enter {
        _ if field.lines => EditorInfo::IME_ACTION_NONE,
        Enter::Plain | Enter::Done => EditorInfo::IME_ACTION_DONE,
        Enter::Go => EditorInfo::IME_ACTION_GO,
        Enter::Next => EditorInfo::IME_ACTION_NEXT,
        Enter::Previous => EditorInfo::IME_ACTION_PREVIOUS,
        Enter::Search => EditorInfo::IME_ACTION_SEARCH,
        Enter::Send => EditorInfo::IME_ACTION_SEND,
    };
    // On its side a phone would show a field of its own over the whole window.
    let beside = EditorInfo::IME_FLAG_NO_EXTRACT_UI | EditorInfo::IME_FLAG_NO_FULLSCREEN;
    let secret = EditorInfo::IME_FLAG_NO_PERSONALIZED_LEARNING;
    enter | beside | if field.secret { secret } else { 0 }
}
