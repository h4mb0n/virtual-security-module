use crate::crypto::pki::CertificateAuthority;

pub struct VsmState {
    initialized: bool,
    certificate_authority: Option<CertificateAuthority>,
}

impl VsmState {
    pub fn new() -> Self {
        VsmState {
            initialized: false,
            certificate_authority: None,
        }
    }
    
    pub fn is_initialized(&self) -> bool {
        self.initialized
    }
    
    pub fn set_initialized(&mut self, value: bool) {
        self.initialized = value;
    }
    
    pub fn get_certificate_authority(&self) -> Option<&CertificateAuthority> {
        self.certificate_authority.as_ref()
    }
    
    pub fn set_certificate_authority(&mut self, ca: CertificateAuthority) {
        self.certificate_authority = Some(ca);
    }
}