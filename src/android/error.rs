use std::num::NonZeroI32;

use super::bindings::android::bluetooth::BluetoothStatusCodes;
use super::bindings::java::lang::Throwable;
use super::vm_context::jni_with_env;
use crate::error::{AttError, ErrorKind};

/// Internal error type for Android.
#[derive(Clone)]
pub enum NativeError {
    GattError(AttError),
    BluetoothStatusCode(BluetoothStatusCode),
    JavaError(java_spaghetti::Global<Throwable>),
    JavaCastError,
    JavaNullResult,
    JavaCallReturnedFalse,
}

unsafe impl Send for NativeError {}
unsafe impl Sync for NativeError {}

impl std::error::Error for NativeError {}

impl std::fmt::Debug for NativeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::GattError(att_err) => write!(f, "GattError({att_err:?})"),
            Self::BluetoothStatusCode(code) => write!(f, "BluetoothStatusCode({code:?})"),
            Self::JavaError(err) => jni_with_env(|env| {
                let th = err.as_ref(env);
                write!(f, "{th:?}")
            }),
            Self::JavaCastError => write!(f, "JavaCastError"),
            Self::JavaNullResult => write!(f, "JavaNullResult"),
            Self::JavaCallReturnedFalse => write!(f, "JavaCallReturnedFalse"),
        }
    }
}

impl std::fmt::Display for NativeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::GattError(att_error) => write!(f, "GATT error: {att_error}"),
            Self::BluetoothStatusCode(st) => write!(f, "{st}"),
            Self::JavaError(err) => jni_with_env(|env| {
                let th = err.as_ref(env);
                write!(f, "Java Throwable: {th:?}")
            }),
            Self::JavaCastError => write!(f, "Java object cast failed"),
            Self::JavaNullResult => write!(f, "Java call unexpectedly returned null"),
            Self::JavaCallReturnedFalse => write!(f, "Java call unexpectedly returned false"),
        }
    }
}

impl From<java_spaghetti::Local<'_, Throwable>> for NativeError {
    fn from(e: java_spaghetti::Local<'_, Throwable>) -> Self {
        Self::JavaError(e.as_global())
    }
}

impl From<AttError> for NativeError {
    fn from(att_error: AttError) -> Self {
        Self::GattError(att_error)
    }
}

impl From<java_spaghetti::CastError> for NativeError {
    fn from(_: java_spaghetti::CastError) -> Self {
        Self::JavaCastError
    }
}

impl From<java_spaghetti::Local<'_, Throwable>> for crate::Error {
    fn from(e: java_spaghetti::Local<'_, Throwable>) -> Self {
        crate::Error::from(NativeError::from(e))
    }
}

impl From<java_spaghetti::CastError> for crate::Error {
    fn from(e: java_spaghetti::CastError) -> Self {
        crate::Error::from(NativeError::from(e))
    }
}

impl From<AttError> for crate::Error {
    fn from(e: AttError) -> Self {
        crate::Error::from(NativeError::GattError(e))
    }
}

impl From<NativeError> for crate::Error {
    fn from(err: NativeError) -> Self {
        use BluetoothStatusCode::*;
        let kind = match &err {
            NativeError::GattError(att_error) => ErrorKind::Protocol(*att_error),
            NativeError::BluetoothStatusCode(code) => match code {
                NotAllowed => ErrorKind::NotAuthorized,
                NotEnabled => ErrorKind::AdapterUnavailable,
                NotBonded => ErrorKind::NotAuthorized,
                GattWriteNotAllowed => ErrorKind::NotAuthorized,
                GattWriteBusy => ErrorKind::NotReady,
                MissingBluetoothConnectPermission => ErrorKind::NotAuthorized,
                ProfileServiceNotBound => ErrorKind::Other,
                Unknown => ErrorKind::Other,
                FeatureNotSupported => ErrorKind::NotSupported,
                UnknownError(_) => ErrorKind::Other,
            },
            NativeError::JavaError(_)
            | NativeError::JavaCastError
            | NativeError::JavaNullResult
            | NativeError::JavaCallReturnedFalse => ErrorKind::Internal,
        };
        let msg = err.to_string();
        crate::Error::new(kind, Some(Box::new(err)), msg)
    }
}

/// See <https://developer.android.com/reference/android/bluetooth/BluetoothStatusCodes>.
#[derive(Clone, Debug)]
pub enum BluetoothStatusCode {
    NotAllowed,
    NotEnabled,
    NotBonded,
    GattWriteNotAllowed,
    GattWriteBusy,
    MissingBluetoothConnectPermission,
    ProfileServiceNotBound,
    Unknown,
    FeatureNotSupported,
    UnknownError(NonZeroI32),
}

impl std::fmt::Display for BluetoothStatusCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let err_str = match self {
            Self::NotAllowed =>
                "Error code indicating that the API call was initiated by neither the system nor the active user.",
            Self::NotEnabled =>
                "Error code indicating that Bluetooth is not enabled.",
            Self::NotBonded =>
                "Error code indicating that the Bluetooth Device specified is not bonded.",
            Self::GattWriteNotAllowed =>
                "A GATT writeCharacteristic request is not permitted on the remote device.",
            Self::GattWriteBusy =>
                "A GATT writeCharacteristic request is not permitted on the remote device.",
            Self::MissingBluetoothConnectPermission =>
                "Error code indicating that the caller does not have the Manifest.permission.BLUETOOTH_CONNECT permission.",
            Self::ProfileServiceNotBound =>
                "Error code indicating that the profile service is not bound.",
            Self::Unknown =>
                "Indicates that an unknown error has occurred.",
            Self::FeatureNotSupported =>
                "Indicates that the feature is not supported.",
            Self::UnknownError(code) => {
                return f.write_str(&format!("Unknown Error with code {code}"));
            }
        };
        f.write_str(err_str)
    }
}

impl From<NonZeroI32> for BluetoothStatusCode {
    fn from(code: NonZeroI32) -> Self {
        let raw_code = code.get();
        match raw_code {
            BluetoothStatusCodes::ERROR_BLUETOOTH_NOT_ALLOWED => Self::NotAllowed,
            BluetoothStatusCodes::ERROR_BLUETOOTH_NOT_ENABLED => Self::NotEnabled,
            BluetoothStatusCodes::ERROR_DEVICE_NOT_BONDED => Self::NotBonded,
            BluetoothStatusCodes::ERROR_GATT_WRITE_NOT_ALLOWED => Self::GattWriteNotAllowed,
            BluetoothStatusCodes::ERROR_GATT_WRITE_REQUEST_BUSY => Self::GattWriteBusy,
            BluetoothStatusCodes::ERROR_MISSING_BLUETOOTH_CONNECT_PERMISSION => {
                Self::MissingBluetoothConnectPermission
            }
            BluetoothStatusCodes::ERROR_PROFILE_SERVICE_NOT_BOUND => Self::ProfileServiceNotBound,
            BluetoothStatusCodes::ERROR_UNKNOWN => Self::Unknown,
            BluetoothStatusCodes::FEATURE_NOT_SUPPORTED => Self::FeatureNotSupported,
            _ => Self::UnknownError(code),
        }
    }
}
