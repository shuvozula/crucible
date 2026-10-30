# MES CRUD Endpoints Plan

## Overview
This document outlines the planned CRUD (Create, Read, Update, Delete) endpoints for all MES models in the backend service. The goal is to implement a comprehensive API that supports basic operations for each model entity.

## Models and Endpoints

### 1. Users
- **GET** `/api/users` - Get all users
- **GET** `/api/users/{id}` - Get user by ID
- **POST** `/api/users` - Create new user
- **PUT** `/api/users/{id}` - Update user by ID
- **DELETE** `/api/users/{id}` - Delete user by ID

### 2. Assets
- **GET** `/api/assets` - Get all assets
- **GET** `/api/assets/{id}` - Get asset by ID
- **POST** `/api/assets` - Create new asset
- **PUT** `/api/assets/{id}` - Update asset by ID
- **DELETE** `/api/assets/{id}` - Delete asset by ID

### 3. Work Centers
- **GET** `/api/work-centers` - Get all work centers
- **GET** `/api/work-centers/{id}` - Get work center by ID
- **POST** `/api/work-centers` - Create new work center
- **PUT** `/api/work-centers/{id}` - Update work center by ID
- **DELETE** `/api/work-centers/{id}` - Delete work center by ID

### 4. Work Orders
- **GET** `/api/work-orders` - Get all work orders
- **GET** `/api/work-orders/{id}` - Get work order by ID
- **POST** `/api/work-orders` - Create new work order
- **PUT** `/api/work-orders/{id}` - Update work order by ID
- **DELETE** `/api/work-orders/{id}` - Delete work order by ID

### 5. Manufacturing Orders
- **GET** `/api/manufacturing-orders` - Get all manufacturing orders
- **GET** `/api/manufacturing-orders/{id}` - Get manufacturing order by ID
- **POST** `/api/manufacturing-orders` - Create new manufacturing order
- **PUT** `/api/manufacturing-orders/{id}` - Update manufacturing order by ID
- **DELETE** `/api/manufacturing-orders/{id}` - Delete manufacturing order by ID

### 6. Purchase Orders
- **GET** `/api/purchase-orders` - Get all purchase orders
- **GET** `/api/purchase-orders/{id}` - Get purchase order by ID
- **POST** `/api/purchase-orders` - Create new purchase order
- **PUT** `/api/purchase-orders/{id}` - Update purchase order by ID
- **DELETE** `/api/purchase-orders/{id}` - Delete purchase order by ID

### 7. Purchase Order Items
- **GET** `/api/purchase-order-items` - Get all purchase order items
- **GET** `/api/purchase-order-items/{id}` - Get purchase order item by ID
- **POST** `/api/purchase-order-items` - Create new purchase order item
- **PUT** `/api/purchase-order-items/{id}` - Update purchase order item by ID
- **DELETE** `/api/purchase-order-items/{id}` - Delete purchase order item by ID

### 8. MBOMs (Manufacturing Bill of Materials)
- **GET** `/api/mboms` - Get all mboms
- **GET** `/api/mboms/{id}` - Get mbom by ID
- **POST** `/api/mboms` - Create new mbom
- **PUT** `/api/mboms/{id}` - Update mbom by ID
- **DELETE** `/api/mboms/{id}` - Delete mbom by ID

### 9. MBOM Items
- **GET** `/api/mbom-items` - Get all mbom items
- **GET** `/api/mbom-items/{id}` - Get mbom item by ID
- **POST** `/api/mbom-items` - Create new mbom item
- **PUT** `/api/mbom-items/{id}` - Update mbom item by ID
- **DELETE** `/api/mbom-items/{id}` - Delete mbom item by ID

### 10. Work Instructions
- **GET** `/api/work-instructions` - Get all work instructions
- **GET** `/api/work-instructions/{id}` - Get work instruction by ID
- **POST** `/api/work-instructions` - Create new work instruction
- **PUT** `/api/work-instructions/{id}` - Update work instruction by ID
- **DELETE** `/api/work-instructions/{id}` - Delete work instruction by ID

### 11. Work Instruction Steps
- **GET** `/api/work-instruction-steps` - Get all work instruction steps
- **GET** `/api/work-instruction-steps/{id}` - Get work instruction step by ID
- **POST** `/api/work-instruction-steps` - Create new work instruction step
- **PUT** `/api/work-instruction-steps/{id}` - Update work instruction step by ID
- **DELETE** `/api/work-instruction-steps/{id}` - Delete work instruction step by ID

### 12. Production Runs
- **GET** `/api/production-runs` - Get all production runs
- **GET** `/api/production-runs/{id}` - Get production run by ID
- **POST** `/api/production-runs` - Create new production run
- **PUT** `/api/production-runs/{id}` - Update production run by ID
- **DELETE** `/api/production-runs/{id}` - Delete production run by ID

### 13. Quality Control Records
- **GET** `/api/quality-control-records` - Get all quality control records
- **GET** `/api/quality-control-records/{id}` - Get quality control record by ID
- **POST** `/api/quality-control-records` - Create new quality control record
- **PUT** `/api/quality-control-records/{id}` - Update quality control record by ID
- **DELETE** `/api/quality-control-records/{id}` - Delete quality control record by ID

## Implementation Approach

1. **Create API modules** for each model in `./backend/src/api/`:
   - Each module will contain the CRUD handlers
   - Each will follow consistent patterns with proper error handling

2. **Add routes** to the main server configuration in `./backend/src/server.rs`

3. **Create service layers** in `./backend/src/services/` for business logic

4. **Implement database operations** using SQLx with appropriate queries for each CRUD operation

## API Response Format
All endpoints will follow a consistent response format:
- Success responses: `{ "status": "success", "data": { ... } }`
- Error responses: `{ "status": "error", "message": "..." }`

## Data Validation
Each endpoint will validate input data using the structs defined in the models, with appropriate constraints for required fields and data types.

## Authentication/Authorization
Endpoints will be secured with proper authentication and authorization checks as needed, following the existing security patterns.
