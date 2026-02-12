const axios = require('axios');
const fs = require('fs');
const path = require('path');

// Load configuration
const config = JSON.parse(fs.readFileSync(path.join(__dirname, 'test-config.json'), 'utf8'));

// Test state
const state = {
    token: null,
    assets: {
        original: null,
        replacement: null
    },
    complaintId: null,
    warrantyId: null
};

// Helpers
function log(msg, type = 'info') {
    const date = new Date().toISOString();
    console.log(`[${date}] [${type.toUpperCase()}] ${msg}`);
}

async function login() {
    log('Logging in as Admin...');
    try {
        const response = await axios.post(`${config.apiBaseUrl}/auth/login`, {
            phone: config.testUsers.admin.phone,
            password: config.testUsers.admin.password
        });
        state.token = response.data.token;
        log('Login successful');
    } catch (error) {
        log(`Login failed: ${error.message}`, 'error');
        process.exit(1);
    }
}

async function createAsset(status, serialPrefix) {
    const serial = `${serialPrefix}-${Date.now()}`;
    log(`Creating asset with serial ${serial} and status ${status}...`);
    try {
        const response = await axios.post(`${config.apiBaseUrl}/api/v1/inventory/assets`, {
            product_id: config.testData.productId,
            outlet_id: config.testData.outletId,
            serial_number: serial,
            status: status,
            condition: 'new'
        }, {
            headers: { Authorization: `Bearer ${state.token}` }
        });
        log(`Asset created: ${response.data.id}`);
        return { id: response.data.id, serialNumber: serial };
    } catch (error) {
        log(`Asset creation failed: ${error.message}`, 'error');
        if (error.response) log(JSON.stringify(error.response.data), 'error');
        throw error;
    }
}

async function markAssetSold(assetId) {
    log(`Marking asset ${assetId} as SOLD...`);
    try {
        await axios.post(`${config.apiBaseUrl}/api/v1/inventory/assets/${assetId}/sold`, {
            customer_name: 'Test Customer',
            customer_phone: '9876543210',
            sold_price: 5000.00
        }, {
            headers: { Authorization: `Bearer ${state.token}` }
        });
        log('Asset marked as sold');
    } catch (error) {
        log(`Failed to mark asset as sold: ${error.message}`, 'error');
        throw error;
    }
}

async function createComplaint(assetId) {
    log(`Creating complaint for asset ${assetId}...`);
    try {
        const response = await axios.post(`${config.apiBaseUrl}/api/v1/complaints`, {
            asset_id: assetId,
            outlet_id: config.testData.outletId, // Complaint needs outlet context
            customer_name: 'Test Customer',
            customer_phone: '9876543210',
            request_type: 'performance',
            priority: 'high',
            title: 'Battery not holding charge',
            description: 'Customer reports battery draining too fast.'
        }, {
            headers: { Authorization: `Bearer ${state.token}` }
        });
        state.complaintId = response.data.id;
        log(`Complaint created: ${state.complaintId}`);
    } catch (error) {
        log(`Complaint creation failed: ${error.message}`, 'error');
        throw error;
    }
}

async function createWarrantyFromComplaint(complaintId) {
    log(`Creating warranty from complaint ${complaintId}...`);
    try {
        const response = await axios.post(`${config.apiBaseUrl}/api/v1/complaints/${complaintId}/warranty`, {
            purchase_date: new Date().toISOString().split('T')[0], // Today
            warranty_expiry: new Date(Date.now() + 365 * 24 * 60 * 60 * 1000).toISOString().split('T')[0], // +1 Year
            notes: 'Generated from test script'
        }, {
            headers: { Authorization: `Bearer ${state.token}` }
        });
        state.warrantyId = response.data.id;
        log(`Warranty created: ${state.warrantyId}`);
        return response.data;
    } catch (error) {
        log(`Warranty creation failed: ${error.message}`, 'error');
        if (error.response) log(JSON.stringify(error.response.data), 'error');
        throw error;
    }
}

async function updateTestReport(warrantyId) {
    log(`Updating test report for warranty ${warrantyId}...`);
    try {
        const testReport = {
            voltage: 10.2,
            cca: 400,
            health: 'replace',
            tester: 'Automated Script'
        };
        await axios.put(`${config.apiBaseUrl}/api/v1/warranties/${warrantyId}/test-report`, {
            test_report: testReport
        }, {
            headers: { Authorization: `Bearer ${state.token}` }
        });
        log('Test report updated');
    } catch (error) {
        log(`Test report update failed: ${error.message}`, 'error');
        throw error;
    }
}

async function executeReplacement(warrantyId, newAssetId) {
    log(`Executing replacement for warranty ${warrantyId} with asset ${newAssetId}...`);
    try {
        const response = await axios.post(`${config.apiBaseUrl}/api/v1/warranties/${warrantyId}/replacement`, {
            replacement_asset_id: newAssetId,
            replacement_reason: 'Defective unit',
            notes: 'Replacement executed by test script',
            org_id: TEST_ORG_ID
        }, {
            headers: { Authorization: `Bearer ${state.token}` }
        });
        log(`Replacement executed. Inventory Movement ID: ${response.data.inventory_movement_id}`);
        return response.data;
    } catch (error) {
        log(`Replacement execution failed: ${error.message}`, 'error');
        if (error.response) log(JSON.stringify(error.response.data), 'error');
        throw error;
    }
}

async function verifyAssetStatus(serialNumber, expectedStatus) {
    log(`Verifying status of asset ${serialNumber}...`);
    try {
        const response = await axios.get(`${config.apiBaseUrl}/api/v1/inventory/assets/${serialNumber}`, {
            headers: { Authorization: `Bearer ${state.token}` }
        });
        if (response.data.status !== expectedStatus) {
            throw new Error(`Expected status ${expectedStatus}, got ${response.data.status}`);
        }
        log(`Asset ${serialNumber} matches expected status: ${expectedStatus}`);
    } catch (error) {
        log(`Asset verification failed: ${error.message}`, 'error');
        throw error;
    }
}

const TEST_ORG_ID = '10000000-0000-0000-0000-000000000001';

async function transitionToInspection(warrantyId) {
    log(`Transitioning warranty ${warrantyId} to inspection...`);
    if (!state.token) log('WARNING: Token is missing!', 'error');
    else log(`Using token: ${state.token.substring(0, 10)}...`);
    try {
        await axios.post(`${config.apiBaseUrl}/api/v1/warranties/${warrantyId}/transition`, {
            action_key: 'start_inspection',
            org_id: TEST_ORG_ID
        }, {
            headers: { Authorization: `Bearer ${state.token}` }
        });
        log('Warranty transitioned to inspection');
    } catch (error) {
        log(`Transition to inspection failed: ${error.message}`, 'error');
        throw error;
    }
}

async function approveReplacement(warrantyId) {
    log(`Approving replacement for warranty ${warrantyId}...`);
    try {
        await axios.post(`${config.apiBaseUrl}/api/v1/warranties/${warrantyId}/transition`, {
            action_key: 'approve',
            org_id: TEST_ORG_ID
        }, {
            headers: { Authorization: `Bearer ${state.token}` }
        });
        log('Warranty replacement approved');
    } catch (error) {
        log(`Approval failed: ${error.message}`, 'error');
        throw error;
    }
}

async function runTest() {
    log('Starting Full Replacement Workflow Test\n');
    try {
        await login();

        // 1. Prepare Original Asset (Sold)
        log('\n--- Step 1: Create Original Asset ---');
        const originalAsset = await createAsset('in_stock', 'ORIGINAL');
        state.assets.original = originalAsset.id;
        await markAssetSold(originalAsset.id);

        // 2. Prepare Replacement Asset (In Stock)
        log('\n--- Step 2: Create Replacement Asset ---');
        const replacementAsset = await createAsset('in_stock', 'REPLACEMENT');
        state.assets.replacement = replacementAsset.id;

        // 3. Create Complaint
        log('\n--- Step 3: Create Complaint ---');
        await createComplaint(state.assets.original);

        // 4. Create Warranty
        log('\n--- Step 4: Create Warranty ---');
        await createWarrantyFromComplaint(state.complaintId);

        // 5. Start Inspection
        log('\n--- Step 5: Start Inspection ---');
        await transitionToInspection(state.warrantyId);

        // 6. Update Test Report
        log('\n--- Step 6: Update Test Report ---');
        await updateTestReport(state.warrantyId);

        // 7. Approve Replacement
        log('\n--- Step 7: Approve Replacement ---');
        await approveReplacement(state.warrantyId);

        // 8. Execute Replacement
        log('\n--- Step 8: Execute Replacement ---');
        await executeReplacement(state.warrantyId, state.assets.replacement);

        // 7. Verify
        log('\n--- Step 7: Verification ---');
        await verifyAssetStatus(originalAsset.serialNumber, 'scrapped');
        await verifyAssetStatus(replacementAsset.serialNumber, 'sold');

        log('\n✅ TEST SUITE PASSED: Warranty Replacement Workflow validated successfully.', 'success');
    } catch (error) {
        log('\n❌ TEST SUITE FAILED', 'error');
        process.exit(1);
    }
}

runTest();
