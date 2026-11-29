use amdsmi::{
    AmdsmiInitFlagsT, AmdsmiProcessorHandle, AmdsmiRasErrStateT, AmdsmiStatusT,
    amdsmi_get_processor_handles, amdsmi_get_socket_handles, amdsmi_init, amdsmi_shut_down,
};
use std::ops::Deref;

pub struct OwnedAmdSmiProcessorHandle(AmdsmiProcessorHandle);

impl OwnedAmdSmiProcessorHandle {
    pub unsafe fn new(index: usize) -> Result<Option<Self>, AmdsmiStatusT> {
        amdsmi_init(AmdsmiInitFlagsT::AmdsmiInitAmdGpus)?;
        let socket_handles = amdsmi_get_socket_handles()?;
        let socket_handle = if let Some(handle) = socket_handles.into_iter().nth(0) {
            handle
        } else {
            return Ok(None);
        };
        if let Some(amd_gpu_handle) = amdsmi_get_processor_handles(socket_handle)?
            .into_iter()
            .nth(index)
        {
            return Ok(Some(Self(amd_gpu_handle)));
        }

        Ok(None)
    }
}

impl Drop for OwnedAmdSmiProcessorHandle {
    fn drop(&mut self) {
        amdsmi_shut_down().expect("Error shutting down AMD SMI")
    }
}

impl Deref for OwnedAmdSmiProcessorHandle {
    type Target = AmdsmiProcessorHandle;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
