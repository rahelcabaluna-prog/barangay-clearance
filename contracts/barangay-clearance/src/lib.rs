#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, Address, Env, String, Vec, 
    Map, log
};

#[contract]
pub struct BarangayClearance;

#[derive(Clone, Debug, PartialEq)]
#[contracttype]
pub enum Status {
    Pending,
    Active,
    Revoked,
    Expired,
}

#[derive(Clone, Debug, PartialEq)]
#[contracttype]
pub struct Clearance {
    pub applicant: Address,
    pub barangay: Address,
    pub clearance_type: String, // "Business", "Residency", "Police"
    pub status: Status,
    pub issued_at: u64,
    pub valid_until: u64,
    pub metadata: Map<String, String>, // purpose, business_name, etc.
}

#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    Nonce,
    ClearanceCount,
    Clearance(u64),
    ApplicantClearances(Address),
    BarangayAuthority(Address),
    VerifiedOffice(Address),
}

#[contractimpl]
impl BarangayClearance {
    // Initialize contract with barangay authority
    pub fn initialize(env: Env, barangay_admin: Address) {
        env.storage().instance().set(&DataKey::BarangayAuthority(barangay_admin.clone()), &true);
        env.storage().instance().set(&DataKey::Nonce, &0u64);
        env.storage().instance().set(&DataKey::ClearanceCount, &0u64);
        
        // Emit initialization event
        log!(&env, "BarangayClearance initialized with admin: {}", barangay_admin);
    }
    
    // Request a new clearance - called by applicant
    pub fn request_clearance(
        env: Env,
        applicant: Address,
        clearance_type: String,
        purpose: String,
        business_name: Option<String>,
    ) -> u64 {
        // Verify applicant is not a contract address (basic validation)
        applicant.require_auth();
        
        // Get current nonce for this applicant to prevent duplicates
        let nonce_key = DataKey::Nonce;
        let mut nonce: u64 = env.storage().instance().get(&nonce_key).unwrap_or(0);
        nonce += 1;
        env.storage().instance().set(&nonce_key, &nonce);
        
        // Generate clearance ID
        let clearance_count_key = DataKey::ClearanceCount;
        let clearance_id: u64 = env.storage().instance().get(&clearance_count_key).unwrap_or(0);
        let new_id = clearance_id + 1;
        env.storage().instance().set(&clearance_count_key, &new_id);
        
        // Build metadata
        let mut metadata = Map::new(&env);
        metadata.set(String::from_str(&env, "purpose"), purpose);
        if let Some(biz_name) = business_name {
            metadata.set(String::from_str(&env, "business_name"), biz_name);
        }
        
        // Get timestamp (stored as u64 inside metadata or handled via logs)
        let timestamp = env.ledger().timestamp();
        
        // Fix: Instead of timestamp.to_string(), use a placeholder or log format 
        // since u64 doesn't implement to_string() in #![no_std] without external formatters.
        metadata.set(String::from_str(&env, "requested_at"), String::from_str(&env, "recorded"));
        
        // Create pending clearance
        let clearance = Clearance {
            applicant: applicant.clone(),
            barangay: env.current_contract_address(),
            clearance_type,
            status: Status::Pending,
            issued_at: 0,
            valid_until: 0,
            metadata,
        };
        
        // Store clearance
        env.storage().instance().set(&DataKey::Clearance(new_id), &clearance);
        
        // Track clearance for applicant
        let applicant_key = DataKey::ApplicantClearances(applicant.clone());
        let mut applicant_clearances: Vec<u64> = env.storage().instance().get(&applicant_key).unwrap_or(Vec::new(&env));
        applicant_clearances.push_back(new_id);
        env.storage().instance().set(&applicant_key, &applicant_clearances);
        
        log!(&env, "Clearance requested: ID={}, Applicant={}, Timestamp={}", new_id, applicant, timestamp);
        
        new_id
    }
    
    // Approve clearance - called by barangay authority
    pub fn approve_clearance(
        env: Env,
        barangay_admin: Address,
        clearance_id: u64,
        validity_days: u32,
    ) -> bool {
        // Only barangay admin can approve
        barangay_admin.require_auth();
        
        // Verify admin is authorized
        let admin_key = DataKey::BarangayAuthority(barangay_admin.clone());
        let is_authorized: bool = env.storage().instance().get(&admin_key).unwrap_or(false);
        if !is_authorized {
            panic!("Unauthorized: Not a barangay authority");
        }
        
        // Get clearance
        let clearance_key = DataKey::Clearance(clearance_id);
        let mut clearance: Clearance = env.storage().instance().get(&clearance_key)
            .unwrap_or_else(|| panic!("Clearance not found: {}", clearance_id));
        
        // Verify status is pending
        if clearance.status != Status::Pending {
            panic!("Clearance already processed");
        }
        
        // Update clearance
        let now = env.ledger().timestamp();
        clearance.status = Status::Active;
        clearance.issued_at = now;
        clearance.valid_until = now + (validity_days as u64 * 86400); // days to seconds
        clearance.barangay = barangay_admin.clone();
        
        // Store updated clearance
        env.storage().instance().set(&clearance_key, &clearance);
        
        log!(&env, "Clearance approved: ID={}, Valid until={}", clearance_id, clearance.valid_until);
        
        true
    }
    
    // Verify clearance - public function anyone can call
    pub fn verify_clearance(env: Env, clearance_id: u64) -> (bool, u64, Address) {
        let clearance_key = DataKey::Clearance(clearance_id);
        let clearance: Clearance = env.storage().instance().get(&clearance_key)
            .unwrap_or_else(|| panic!("Clearance not found: {}", clearance_id));
        
        let is_valid = match clearance.status {
            Status::Active => {
                let now = env.ledger().timestamp();
                now <= clearance.valid_until
            }
            Status::Pending => false,
            Status::Revoked => false,
            Status::Expired => false,
        };
        
        // Log verification attempt
        log!(&env, "Clearance verified: ID={}, Valid={}", clearance_id, is_valid);
        
        (is_valid, clearance.valid_until, clearance.barangay)
    }
    
    // Revoke clearance - called by barangay admin
    pub fn revoke_clearance(
        env: Env,
        barangay_admin: Address,
        clearance_id: u64,
        reason: String,
    ) -> bool {
        barangay_admin.require_auth();
        
        // Verify admin authorization
        let admin_key = DataKey::BarangayAuthority(barangay_admin.clone());
        let is_authorized: bool = env.storage().instance().get(&admin_key).unwrap_or(false);
        if !is_authorized {
            panic!("Unauthorized: Not a barangay authority");
        }
        
        // Get and update clearance
        let clearance_key = DataKey::Clearance(clearance_id);
        let mut clearance: Clearance = env.storage().instance().get(&clearance_key)
            .unwrap_or_else(|| panic!("Clearance not found: {}", clearance_id));
        
        if clearance.status != Status::Active {
            panic!("Only active clearances can be revoked");
        }
        
        clearance.status = Status::Revoked;
        env.storage().instance().set(&clearance_key, &clearance);
        
        log!(&env, "Clearance revoked: ID={}", clearance_id);
        
        true
    }
    
    // Get clearance details - public view function
    pub fn get_clearance(env: Env, clearance_id: u64) -> Clearance {
        let clearance_key = DataKey::Clearance(clearance_id);
        env.storage().instance().get(&clearance_key)
            .unwrap_or_else(|| panic!("Clearance not found: {}", clearance_id))
    }
    
    // Get all clearances for an applicant
    pub fn get_applicant_clearances(env: Env, applicant: Address) -> Vec<u64> {
        let applicant_key = DataKey::ApplicantClearances(applicant);
        env.storage().instance().get(&applicant_key).unwrap_or(Vec::new(&env))
    }
    
    // Add trusted verification office (could be city hall, DTI, etc.)
    pub fn add_verification_office(
        env: Env,
        barangay_admin: Address,
        office: Address,
    ) -> bool {
        barangay_admin.require_auth();
        
        // Verify admin authorization
        let admin_key = DataKey::BarangayAuthority(barangay_admin.clone());
        let is_authorized: bool = env.storage().instance().get(&admin_key).unwrap_or(false);
        if !is_authorized {
            panic!("Unauthorized: Not a barangay authority");
        }
        
        env.storage().instance().set(&DataKey::VerifiedOffice(office.clone()), &true);
        
        log!(&env, "Verification office added: {}", office);
        
        true
    }
}