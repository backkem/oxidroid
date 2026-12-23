//! `android.telecom.CallControl`.

use core::ops::Deref;

use oxidroid_jni::{Answer, Class, ClassCell, Env, Error, Is, Level, Method, Object};

use crate::android::os::{Once, Outcome, OutcomeReceiver, OutcomeReceiverRust};
use crate::android::telecom::{CallEndpoint, CallException, DisconnectCause};
use crate::java::lang::Void;
use crate::java::util::Executor;

/// `public final class android.telecom.CallControl`: the app's hold on a call Telecom has: each
/// request answers through its receiver, on the executor given.
#[repr(transparent)]
pub struct CallControl(Object);

// SAFETY: generated from `android/telecom/CallControl.class`: `#[repr(transparent)]` over `Object`,
// its superclass; its own cell.
unsafe impl Class for CallControl {
    const NAME: &'static str = "android/telecom/CallControl";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(CallControl::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<CallControl> for CallControl {}

impl Deref for CallControl {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl CallControl {
    /// `public void answer(int videoState, @NonNull java.util.concurrent.Executor executor,
    /// @NonNull android.os.OutcomeReceiver<Void, android.telecom.CallException> callback)`.
    pub fn answer<'l>(
        &self,
        env: &mut Env<'l>,
        video_state: i32,
        executor: &Executor,
        callback: &OutcomeReceiver<Void, CallException>,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("answer");
        env.call::<CallControl, _, _>(self, &M, (video_state, executor, callback))
    }

    /// `public void setActive(@NonNull java.util.concurrent.Executor executor, @NonNull
    /// android.os.OutcomeReceiver<Void, android.telecom.CallException> callback)`.
    pub fn set_active<'l>(
        &self,
        env: &mut Env<'l>,
        executor: &Executor,
        callback: &OutcomeReceiver<Void, CallException>,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("setActive");
        env.call::<CallControl, _, _>(self, &M, (executor, callback))
    }

    /// `public void disconnect(@NonNull android.telecom.DisconnectCause disconnectCause, @NonNull
    /// java.util.concurrent.Executor executor, @NonNull
    /// android.os.OutcomeReceiver<Void, android.telecom.CallException> callback)`.
    pub fn disconnect<'l>(
        &self,
        env: &mut Env<'l>,
        disconnect_cause: &DisconnectCause,
        executor: &Executor,
        callback: &OutcomeReceiver<Void, CallException>,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("disconnect");
        env.call::<CallControl, _, _>(self, &M, (disconnect_cause, executor, callback))
    }

    /// `public void requestCallEndpointChange(@NonNull android.telecom.CallEndpoint endpoint,
    /// @NonNull java.util.concurrent.Executor executor, @NonNull
    /// android.os.OutcomeReceiver<Void, android.telecom.CallException> callback)`.
    pub fn request_call_endpoint_change<'l>(
        &self,
        env: &mut Env<'l>,
        endpoint: &CallEndpoint,
        executor: &Executor,
        callback: &OutcomeReceiver<Void, CallException>,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("requestCallEndpointChange");
        env.call::<CallControl, _, _>(self, &M, (endpoint, executor, callback))
    }

    /// `public void setInactive(@NonNull java.util.concurrent.Executor executor, @NonNull
    /// android.os.OutcomeReceiver<Void, android.telecom.CallException> callback)`.
    pub fn set_inactive<'l>(
        &self,
        env: &mut Env<'l>,
        executor: &Executor,
        callback: &OutcomeReceiver<Void, CallException>,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::new("setInactive");
        env.call::<CallControl, _, _>(self, &M, (executor, callback))
    }

    /// `public void requestMuteState(boolean isMuted, @NonNull java.util.concurrent.Executor
    /// executor, @NonNull android.os.OutcomeReceiver<Void, android.telecom.CallException>
    /// callback)`, added in API level 35, behind a flag there: on a device below it,
    /// [`Error::Newer`], and on one whose flag is off, [`Error::Missing`].
    pub fn request_mute_state<'l>(
        &self,
        env: &mut Env<'l>,
        is_muted: bool,
        executor: &Executor,
        callback: &OutcomeReceiver<Void, CallException>,
    ) -> Result<(), Error<'l>> {
        static M: Method = Method::since("requestMuteState", Level::new(35, 0));
        env.call::<CallControl, _, _>(self, &M, (is_muted, executor, callback))
    }

    /// [`CallControl::answer`] with its answer as a future: the first answer its callback is given,
    /// which then closes itself.
    pub fn answer_async<'l>(
        &self,
        env: &mut Env<'l>,
        video_state: i32,
        executor: &Executor,
    ) -> Result<Answer<Outcome<Void, CallException>>, Error<'l>> {
        let (answerer, answer) = oxidroid_jni::answer();
        let callback = OutcomeReceiverRust::new(env, Once::new(answerer))?;
        self.answer(env, video_state, executor, &callback)?;
        Ok(answer)
    }

    /// [`CallControl::set_active`] with its answer as a future: the first answer its callback is
    /// given, which then closes itself.
    pub fn set_active_async<'l>(
        &self,
        env: &mut Env<'l>,
        executor: &Executor,
    ) -> Result<Answer<Outcome<Void, CallException>>, Error<'l>> {
        let (answerer, answer) = oxidroid_jni::answer();
        let callback = OutcomeReceiverRust::new(env, Once::new(answerer))?;
        self.set_active(env, executor, &callback)?;
        Ok(answer)
    }

    /// [`CallControl::disconnect`] with its answer as a future: the first answer its callback is
    /// given, which then closes itself.
    pub fn disconnect_async<'l>(
        &self,
        env: &mut Env<'l>,
        disconnect_cause: &DisconnectCause,
        executor: &Executor,
    ) -> Result<Answer<Outcome<Void, CallException>>, Error<'l>> {
        let (answerer, answer) = oxidroid_jni::answer();
        let callback = OutcomeReceiverRust::new(env, Once::new(answerer))?;
        self.disconnect(env, disconnect_cause, executor, &callback)?;
        Ok(answer)
    }

    /// [`CallControl::request_call_endpoint_change`] with its answer as a future: the first answer
    /// its callback is given, which then closes itself.
    pub fn request_call_endpoint_change_async<'l>(
        &self,
        env: &mut Env<'l>,
        endpoint: &CallEndpoint,
        executor: &Executor,
    ) -> Result<Answer<Outcome<Void, CallException>>, Error<'l>> {
        let (answerer, answer) = oxidroid_jni::answer();
        let callback = OutcomeReceiverRust::new(env, Once::new(answerer))?;
        self.request_call_endpoint_change(env, endpoint, executor, &callback)?;
        Ok(answer)
    }

    /// [`CallControl::set_inactive`] with its answer as a future: the first answer its callback is
    /// given, which then closes itself.
    pub fn set_inactive_async<'l>(
        &self,
        env: &mut Env<'l>,
        executor: &Executor,
    ) -> Result<Answer<Outcome<Void, CallException>>, Error<'l>> {
        let (answerer, answer) = oxidroid_jni::answer();
        let callback = OutcomeReceiverRust::new(env, Once::new(answerer))?;
        self.set_inactive(env, executor, &callback)?;
        Ok(answer)
    }

    /// [`CallControl::request_mute_state`] with its answer as a future: the first answer its
    /// callback is given, which then closes itself.
    pub fn request_mute_state_async<'l>(
        &self,
        env: &mut Env<'l>,
        is_muted: bool,
        executor: &Executor,
    ) -> Result<Answer<Outcome<Void, CallException>>, Error<'l>> {
        let (answerer, answer) = oxidroid_jni::answer();
        let callback = OutcomeReceiverRust::new(env, Once::new(answerer))?;
        self.request_mute_state(env, is_muted, executor, &callback)?;
        Ok(answer)
    }
}
