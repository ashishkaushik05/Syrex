#!/usr/bin/env node

/**
 * Seed Script for E2E Testing
 * Creates test users, organization, outlet, products, and assets
 */

const http = require('http');

const BASE_URL = process.env.API_URL || 'http://localhost:8080';

function request(method, path, body = null, token = null) {
    return new Promise((resolve, reject) => {
        const url = new URL(path, BASE_URL);
        const options = {
            method,
            hostname: url.hostname,
            port: url.port || 8080,
            path: url.pathname + url.search,
            headers: {
                'Content-Type': 'application/json',
                'Accept': 'application/json'
            }
        };

        if (token) {
            options.headers['Cookie'] = `syrex_session=${token}`;
        }

        if (body) {
            const bodyStr = JSON.stringify(body);
            options.headers['Content-Length'] = Buffer.byteLength(bodyStr);
        }

        const req = http.request(options, (res) => {
            let data = '';
            res.on('data', chunk => data += chunk);
            res.on('end', () => {
                try {
                    const parsed = data ? JSON.parse(data) : {};
                    resolve({ status: res.statusCode, headers: res.headers, body: parsed });
                } catch (e) {
                    resolve({ status: res.statusCode, headers: res.headers, body: data });
                }
            });
        });

        req.on('error', reject);

        if (body) {
            req.write(JSON.stringify(body));
        }

        req.end();
    });
}

async function main() {
    console.log('🌱 Seeding test data for E2E validation...\n');

    try {
        // Create test users
        const users = [
            { phone: '9876543210', password: 'password123', name: 'Test Customer', email: 'customer@test.com' },
            { phone: '9876543211', password: 'password123', name: 'Test Engineer', email: 'engineer@test.com' },
            { phone: '9876543212', password: 'password123', name: 'Test RM', email: 'rm@test.com' },
            { phone: '9876543213', password: 'password123', name: 'Test Service Head', email: 'head@test.com' }
        ];

        console.log('Creating users...');
        for (const user of users) {
            const res = await request('POST', '/auth/users', user);
            if (res.status === 201) {
                console.log(`✅ Created user: ${user.name} (${user.phone})`);
            } else if (res.status === 409 || (res.body && res.body.error && res.body.error.message && res.body.error.message.includes('already exists'))) {
                console.log(`ℹ️  User already exists: ${user.name} (${user.phone})`);
            } else {
                console.error(`❌ Failed to create user ${user.name}:`, res.body);
            }
        }

        console.log('\n✅ Seed data creation complete!');
        console.log('\nNote: You still need to manually seed:');
        console.log('  - Organization and Outlet data');
        console.log('  - Product catalog');
        console.log('  - Asset inventory (faulty and replacement assets)');
        console.log('  - User roles and permissions');
        console.log('\nOr run SQL migrations/seeds if available.');

    } catch (error) {
        console.error('\n❌ Seed failed:', error.message);
        process.exit(1);
    }
}

main();
