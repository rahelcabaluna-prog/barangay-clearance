#![cfg(test)]
use soroban_sdk::{testutils::Address as _, Address, Env, String, Map, vec};
use crate::{BarangayClearance, Clearance, Status};

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_happy_path_mvp() {
        // Setup
        let env = Env::default();
        env.mock_all_auths();
        
        // Create addresses
        let barangay_admin = Address::random(&env);
        let applicant = Address::random(&env);
        let verifier = Address::random(&env);
        
        // Initialize contract
        let contract_id = env.register_contract(None, BarangayClearance);
        let client = BarangayClearanceClient::new(&env, &contract_id);
        client.initialize(&barangay_admin);
        
        // 1. Applicant requests clearance
        let clearance_type = String::from_str(&env, "Business");
        let purpose = String::from_str(&env, "DTI Registration");
        let business_name = String::from_str(&env, "Maria's Sari-Sari Store");
        
        let clearance_id = client.request_clearance(
            &applicant,
            &clearance_type,
            &purpose,
            &Some(business_name.clone()),
        );
        
        // Verify pending status
        let clearance = client.get_clearance(&clearance_id);
        assert_eq!(clearance.status, Status::Pending);
        assert_eq!(clearance.applicant, applicant);
        
        // 2. Barangay approves clearance
        let validity_days = 180u32;
        let result = client.approve_clearance(&barangay_admin, &clearance_id, &validity_days);
        assert!(result);
        
        // 3. Verify clearance
        let (is_valid, valid_until, issuing_barangay) = client.verify_clearance(&clearance_id);
        assert!(is_valid);
        assert_eq!(issuing_barangay, barangay_admin);
        assert!(valid_until > env.ledger().timestamp());
        
        // Verify state in storage
        let updated_clearance = client.get_clearance(&clearance_id);
        assert_eq!(updated_clearance.status, Status::Active);
        assert_eq!(updated_clearance.issued_at, env.ledger().timestamp());
        assert_eq!(updated_clearance.valid_until, valid_until);
    }
    
    #[test]
    fn test_unauthorized_approval_fails() {
        let env = Env::default();
        env.mock_all_auths();
        
        let barangay_admin = Address::random(&env);
        let unauthorized = Address::random(&env);
        let applicant = Address::random(&env);
        
        let contract_id = env.register_contract(None, BarangayClearance);
        let client = BarangayClearanceClient::new(&env, &contract_id);
        client.initialize(&barangay_admin);
        
        // Request clearance
        let clearance_type = String::from_str(&env, "Residency");
        let purpose = String::from_str(&env, "School Enrollment");
        let clearance_id = client.request_clearance(
            &applicant,
            &clearance_type,
            &purpose,
            &None,
        );
        
        // Try to approve with unauthorized address (should panic)
        let result = std::panic::catch_unwind(|| {
            client.approve_clearance(&unauthorized, &clearance_id, &30u32);
        });
        assert!(result.is_err());
    }
    
    #[test]
    fn test_clearance_expiry_verification() {
        let env = Env::default();
        env.mock_all_auths();
        
        let barangay_admin = Address::random(&env);
        let applicant = Address::random(&env);
        
        let contract_id = env.register_contract(None, BarangayClearance);
        let client = BarangayClearanceClient::new(&env, &contract_id);
        client.initialize(&barangay_admin);
        
        // Request and approve clearance with 1 day validity
        let clearance_type = String::from_str(&env, "Police");
        let purpose = String::from_str(&env, "Travel");
        let clearance_id = client.request_clearance(
            &applicant,
            &clearance_type,
            &purpose,
            &None,
        );
        client.approve_clearance(&barangay_admin, &clearance_id, &1u32);
        
        // Advance time past expiry
        env.ledger().with_mut(|li| {
            li.timestamp = li.timestamp + 86401; // 1 day + 1 second
        });
        
        // Verify should return false (expired)
        let (is_valid, _, _) = client.verify_clearance(&clearance_id);
        assert!(!is_valid);
    }
    
    #[test]
    fn test_revoke_clearance() {
        let env = Env::default();
        env.mock_all_auths();
        
        let barangay_admin = Address::random(&env);
        let applicant = Address::random(&env);
        
        let contract_id = env.register_contract(None, BarangayClearance);
        let client = BarangayClearanceClient::new(&env, &contract_id);
        client.initialize(&barangay_admin);
        
        // Create and approve clearance
        let clearance_type = String::from_str(&env, "Business");
        let purpose = String::from_str(&env, "Permit");
        let clearance_id = client.request_clearance(
            &applicant,
            &clearance_type,
            &purpose,
            &None,
        );
        client.approve_clearance(&barangay_admin, &clearance_id, &30u32);
        
        // Verify it's active
        let (is_valid, _, _) = client.verify_clearance(&clearance_id);
        assert!(is_valid);
        
        // Revoke clearance
        let reason = String::from_str(&env, "Violation found");
        let result = client.revoke_clearance(&barangay_admin, &clearance_id, &reason);
        assert!(result);
        
        // Verify it's no longer valid
        let (is_valid_after, _, _) = client.verify_clearance(&clearance_id);
        assert!(!is_valid_after);
        
        // Check stored state
        let clearance = client.get_clearance(&clearance_id);
        assert_eq!(clearance.status, Status::Revoked);
    }
    
    #[test]
    fn test_applicant_clearance_tracking() {
        let env = Env::default();
        env.mock_all_auths();
        
        let barangay_admin = Address::random(&env);
        let applicant = Address::random(&env);
        
        let contract_id = env.register_contract(None, BarangayClearance);
        let client = BarangayClearanceClient::new(&env, &contract_id);
        client.initialize(&barangay_admin);
        
        // Request 3 clearances
        let clearance_type = String::from_str(&env, "Business");
        let purpose = String::from_str(&env, "DTI");
        
        let id1 = client.request_clearance(&applicant, &clearance_type, &purpose, &None);
        let id2 = client.request_clearance(&applicant, &clearance_type, &purpose, &None);
        let id3 = client.request_clearance(&applicant, &clearance_type, &purpose, &None);
        
        // Approve one of them
        client.approve_clearance(&barangay_admin, &id2, &30u32);
        
        // Get all applicant clearances
        let applicant_ids = client.get_applicant_clearances(&applicant);
        assert_eq!(applicant_ids.len(), 3);
        assert!(applicant_ids.contains(&id1));
        assert!(applicant_ids.contains(&id2));
        assert!(applicant_ids.contains(&id3));
        
        // Verify each clearance state
        let clearance1 = client.get_clearance(&id1);
        assert_eq!(clearance1.status, Status::Pending);
        
        let clearance2 = client.get_clearance(&id2);
        assert_eq!(clearance2.status, Status::Active);
        
        let clearance3 = client.get_clearance(&id3);
        assert_eq!(clearance3.status, Status::Pending);
    }
}