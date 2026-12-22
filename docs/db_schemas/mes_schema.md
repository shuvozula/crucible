# Crucible Manufacturing Software Database Schema

## Overview
This schema designs a comprehensive database for a manufacturing software system that handles Work-Orders, Manufacturing-Orders, Purchase-Orders, MBOMs (Manufacturing Bill of Materials), and Work-Instructions for parts manufacturing.

## Core Entities

### Users Table
```sql
CREATE TABLE users (
    id SERIAL PRIMARY KEY,
    username VARCHAR(50) UNIQUE NOT NULL,
    email VARCHAR(255) UNIQUE NOT NULL,
    password_hash VARCHAR(255) NOT NULL,
    first_name VARCHAR(100),
    last_name VARCHAR(100),
    role VARCHAR(50) NOT NULL, -- 'operator', 'manager', 'engineer', 'admin'
    department VARCHAR(100),
    is_active BOOLEAN DEFAULT TRUE,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);
```

### Assets Table
```sql
CREATE TABLE assets (
    id SERIAL PRIMARY KEY,
    asset_code VARCHAR(50) UNIQUE NOT NULL,
    name VARCHAR(255) NOT NULL,
    description TEXT,
    category VARCHAR(100),
    unit_of_measure VARCHAR(20),
    weight DECIMAL(10, 3),
    dimensions VARCHAR(100),
    status VARCHAR(20) DEFAULT 'active', -- 'active', 'inactive', 'discontinued'
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);
```

### Work Centers Table
```sql
CREATE TABLE work_centers (
    id SERIAL PRIMARY KEY,
    code VARCHAR(50) UNIQUE NOT NULL,
    name VARCHAR(255) NOT NULL,
    description TEXT,
    location VARCHAR(100),
    capacity INTEGER,
    is_active BOOLEAN DEFAULT TRUE,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);
```

### Work-Orders Table
```sql
CREATE TABLE work_orders (
    id SERIAL PRIMARY KEY,
    work_order_number VARCHAR(50) UNIQUE NOT NULL,
    product_id INTEGER REFERENCES products(id),
    quantity DECIMAL(10, 3) NOT NULL,
    priority VARCHAR(20) DEFAULT 'medium', -- 'low', 'medium', 'high', 'urgent'
    status VARCHAR(20) DEFAULT 'pending', -- 'pending', 'approved', 'in_progress', 'completed', 'cancelled'
    planned_start_date DATE,
    planned_end_date DATE,
    actual_start_date TIMESTAMP,
    actual_end_date TIMESTAMP,
    assigned_to INTEGER REFERENCES users(id),
    notes TEXT,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);
```

### Manufacturing Orders Table
```sql
CREATE TABLE manufacturing_orders (
    id SERIAL PRIMARY KEY,
    mo_number VARCHAR(50) UNIQUE NOT NULL,
    work_order_id INTEGER REFERENCES work_orders(id),
    product_id INTEGER REFERENCES products(id),
    quantity DECIMAL(10, 3) NOT NULL,
    status VARCHAR(20) DEFAULT 'draft', -- 'draft', 'approved', 'in_progress', 'completed', 'cancelled'
    planned_start_date DATE,
    planned_end_date DATE,
    actual_start_date TIMESTAMP,
    actual_end_date TIMESTAMP,
    work_center_id INTEGER REFERENCES work_centers(id),
    assigned_to INTEGER REFERENCES users(id),
    notes TEXT,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);
```

### Purchase Orders Table
```sql
CREATE TABLE purchase_orders (
    id SERIAL PRIMARY KEY,
    po_number VARCHAR(50) UNIQUE NOT NULL,
    supplier_name VARCHAR(255) NOT NULL,
    supplier_id INTEGER, -- Could reference a suppliers table
    order_date DATE NOT NULL,
    delivery_date DATE,
    status VARCHAR(20) DEFAULT 'pending', -- 'pending', 'approved', 'in_progress', 'received', 'cancelled'
    total_amount DECIMAL(12, 2),
    currency VARCHAR(3) DEFAULT 'USD',
    notes TEXT,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);
```

### Purchase Order Items Table
```sql
CREATE TABLE purchase_order_items (
    id SERIAL PRIMARY KEY,
    purchase_order_id INTEGER REFERENCES purchase_orders(id) ON DELETE CASCADE,
    product_id INTEGER REFERENCES products(id),
    quantity DECIMAL(10, 3) NOT NULL,
    unit_price DECIMAL(10, 2) NOT NULL,
    total_price DECIMAL(12, 2) NOT NULL,
    delivery_date DATE,
    notes TEXT
);
```

### MBOM (Manufacturing Bill of Materials) Table
```sql
CREATE TABLE mboms (
    id SERIAL PRIMARY KEY,
    product_id INTEGER REFERENCES products(id),
    version VARCHAR(20) NOT NULL,
    description TEXT,
    effective_date DATE,
    status VARCHAR(20) DEFAULT 'active', -- 'active', 'inactive', 'draft'
    created_by INTEGER REFERENCES users(id),
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);
```

### MBOM Items Table (Many-to-Many relationship)
```sql
CREATE TABLE mbom_items (
    id SERIAL PRIMARY KEY,
    mbom_id INTEGER REFERENCES mboms(id) ON DELETE CASCADE,
    component_product_id INTEGER REFERENCES products(id),
    quantity DECIMAL(10, 3) NOT NULL,
    unit_of_measure VARCHAR(20),
    bom_level INTEGER DEFAULT 1,
    sequence_number INTEGER,
    notes TEXT
);
```

### Work Instructions Table
```sql
CREATE TABLE work_instructions (
    id SERIAL PRIMARY KEY,
    product_id INTEGER REFERENCES products(id),
    version VARCHAR(20) NOT NULL,
    title VARCHAR(255) NOT NULL,
    description TEXT,
    content TEXT, -- Could be HTML or markdown
    status VARCHAR(20) DEFAULT 'draft', -- 'draft', 'approved', 'obsolete' ('active' legacy, unused)
    created_by INTEGER REFERENCES users(id),
    approved_by INTEGER REFERENCES users(id),
    approved_at TIMESTAMP,
    effective_date DATE,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);
```

### Work Instruction Steps Table
```sql
CREATE TABLE work_instruction_steps (
    id SERIAL PRIMARY KEY,
    work_instruction_id INTEGER REFERENCES work_instructions(id) ON DELETE CASCADE,
    step_number INTEGER NOT NULL,
    description TEXT NOT NULL,
    required_tools TEXT,
    safety_precautions TEXT,
    quality_checkpoints TEXT,
    estimated_time DECIMAL(5, 2), -- in minutes
    sequence_number INTEGER,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);
```

### Production Runs Table (Tracks actual manufacturing)
```sql
CREATE TABLE production_runs (
    id SERIAL PRIMARY KEY,
    manufacturing_order_id INTEGER REFERENCES manufacturing_orders(id),
    work_center_id INTEGER REFERENCES work_centers(id),
    operator_id INTEGER REFERENCES users(id),
    start_time TIMESTAMP,
    end_time TIMESTAMP,
    actual_quantity DECIMAL(10, 3),
    status VARCHAR(20) DEFAULT 'in_progress', -- 'planned', 'in_progress', 'completed', 'cancelled'
    notes TEXT,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);
```

### Quality Control Records Table
```sql
CREATE TABLE quality_control_records (
    id SERIAL PRIMARY KEY,
    production_run_id INTEGER REFERENCES production_runs(id),
    product_id INTEGER REFERENCES products(id),
    inspection_date DATE NOT NULL,
    inspector_id INTEGER REFERENCES users(id),
    status VARCHAR(20) DEFAULT 'pending', -- 'pending', 'passed', 'failed'
    findings TEXT,
    corrective_actions TEXT,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);
```

## ERD Representation (Mermaid)

```mermaid
erDiagram
    USERS ||--o{ WORK_ORDERS : creates
    USERS ||--o{ MANUFACTURING_ORDERS : assigns
    USERS ||--o{ PURCHASE_ORDERS : creates
    USERS ||--o{ MBOMS : creates
    USERS ||--o{ WORK_INSTRUCTIONS : creates
    
    ASSETS ||--o{ WORK_ORDERS : for
    ASSETS ||--o{ MANUFACTURING_ORDERS : for
    ASSETS ||--o{ MBOM_ITEMS : components
    ASSETS ||--o{ WORK_INSTRUCTIONS : for
    ASSETS ||--o{ PURCHASE_ORDER_ITEMS : required_by
    ASSETS ||--o{ PRODUCTION_RUNS : produces
    
    WORK_CENTERS ||--o{ MANUFACTURING_ORDERS : used_in
    WORK_CENTERS ||--o{ PRODUCTION_RUNS : operates_in
    
    WORK_ORDERS ||--o{ MANUFACTURING_ORDERS : generates
    
    MBOMS ||--o{ MBOM_ITEMS : contains
    
    WORK_INSTRUCTIONS ||--o{ WORK_INSTRUCTION_STEPS : has
    
    MANUFACTURING_ORDERS ||--o{ PRODUCTION_RUNS : executes
    MANUFACTURING_ORDERS ||--o{ QUALITY_CONTROL_RECORDS : inspected
    
    PURCHASE_ORDERS ||--o{ PURCHASE_ORDER_ITEMS : contains
    
    PRODUCTION_RUNS ||--o{ QUALITY_CONTROL_RECORDS : generates

    USERS {
        int id PK
        string username UK
        string email UK
        string password_hash
        string first_name
        string last_name
        string role
        string department
        boolean is_active
        timestamp created_at
        timestamp updated_at
    }

    ASSETS {
        int id PK
        string asset_code UK
        string name
        text description
        string category
        string unit_of_measure
        decimal weight
        string dimensions
        string status
        timestamp created_at
        timestamp updated_at
    }

    WORK_CENTERS {
        int id PK
        string code UK
        string name
        text description
        string location
        int capacity
        boolean is_active
        timestamp created_at
        timestamp updated_at
    }

    WORK_ORDERS {
        int id PK
        string work_order_number UK
        int product_id FK
        decimal quantity
        string priority
        string status
        date planned_start_date
        date planned_end_date
        timestamp actual_start_date
        timestamp actual_end_date
        int assigned_to FK
        text notes
        timestamp created_at
        timestamp updated_at
    }

    MANUFACTURING_ORDERS {
        int id PK
        string mo_number UK
        int work_order_id FK
        int product_id FK
        decimal quantity
        string status
        date planned_start_date
        date planned_end_date
        timestamp actual_start_date
        timestamp actual_end_date
        int work_center_id FK
        int assigned_to FK
        text notes
        timestamp created_at
        timestamp updated_at
    }

    PURCHASE_ORDERS {
        int id PK
        string po_number UK
        string supplier_name
        int supplier_id
        date order_date
        date delivery_date
        string status
        decimal total_amount
        string currency
        text notes
        timestamp created_at
        timestamp updated_at
    }

    PURCHASE_ORDER_ITEMS {
        int id PK
        int purchase_order_id FK
        int product_id FK
        decimal quantity
        decimal unit_price
        decimal total_price
        date delivery_date
        text notes
    }

    MBOMS {
        int id PK
        int product_id FK
        string version
        text description
        date effective_date
        string status
        int created_by FK
        timestamp created_at
        timestamp updated_at
    }

    MBOM_ITEMS {
        int id PK
        int mbom_id FK
        int component_product_id FK
        decimal quantity
        string unit_of_measure
        int bom_level
        int sequence_number
        text notes
    }

    WORK_INSTRUCTIONS {
        int id PK
        int product_id FK
        string version
        string title
        text description
        text content
        string status
        int created_by FK
        int approved_by FK
        timestamp approved_at
        date effective_date
        timestamp created_at
        timestamp updated_at
    }

    WORK_INSTRUCTION_STEPS {
        int id PK
        int work_instruction_id FK
        int step_number
        text description
        text required_tools
        text safety_precautions
        text quality_checkpoints
        decimal estimated_time
        int sequence_number
        timestamp created_at
        timestamp updated_at
    }

    PRODUCTION_RUNS {
        int id PK
        int manufacturing_order_id FK
        int work_center_id FK
        int operator_id FK
        timestamp start_time
        timestamp end_time
        decimal actual_quantity
        string status
        text notes
        timestamp created_at
        timestamp updated_at
    }

    QUALITY_CONTROL_RECORDS {
        int id PK
        int production_run_id FK
        int product_id FK
        date inspection_date
        int inspector_id FK
        string status
        text findings
        text corrective_actions
        timestamp created_at
        timestamp updated_at
    }
```

## Index Recommendations

1. **Users table**:
   - `idx_users_username`
   - `idx_users_email`
   - `idx_users_role`

2. **Products table**:
   - `idx_products_product_code`
   - `idx_products_category`

3. **Work-Orders table**:
   - `idx_work_orders_work_order_number`
   - `idx_work_orders_status`
   - `idx_work_orders_planned_start_date`
   - `idx_work_orders_assigned_to`

4. **Manufacturing Orders table**:
   - `idx_manufacturing_orders_mo_number`
   - `idx_manufacturing_orders_status`
   - `idx_manufacturing_orders_work_center_id`

5. **Purchase Orders table**:
   - `idx_purchase_orders_po_number`
   - `idx_purchase_orders_status`
   - `idx_purchase_orders_order_date`

6. **MBOMs table**:
   - `idx_mboms_product_id`
   - `idx_mboms_version`

7. **Work Instructions table**:
   - `idx_work_instructions_product_id`
   - `idx_work_instructions_version`

8. **Production Runs table**:
   - `idx_production_runs_manufacturing_order_id`
   - `idx_production_runs_status`
   - `idx_production_runs_start_time`

## Normalization Analysis

This schema follows Third Normal Form (3NF) with:
- All tables have primary keys
- No partial dependencies
- No transitive dependencies
- Proper foreign key relationships
- Appropriate data types for each field
- Support for versioning in MBOMs and Work Instructions
- Soft delete patterns implemented where appropriate

## Key Features

1. **Work Order Management**: Complete tracking from creation to completion
2. **Manufacturing Order Processing**: Integration with work orders and production planning
3. **Purchase Order Tracking**: Full lifecycle management including supplier relationships
4. **MBOM Support**: Hierarchical bill of materials with version control
5. **Work Instructions**: Detailed manufacturing steps with safety and quality checkpoints
6. **Production Run Tracking**: Actual manufacturing execution with operator assignment
7. **Quality Control**: Inspection records tied to production runs
8. **User Roles**: Different access levels for operators, managers, engineers, and admins

## Potential Issues and Solutions

1. **Performance with large volumes**:
   - Solution: Proper indexing on frequently queried columns
   - Solution: Consider partitioning by date ranges for historical data

2. **Complex relationships**:
   - Solution: Clear foreign key constraints to maintain data integrity
   - Solution: Use views for common queries

3. **Version control**:
   - Solution: Separate versioned tables for MBOMs and Work Instructions
   - Solution: Timestamps for effective dates

4. **Reporting and analytics**:
   - Solution: Materialized views or summary tables for frequently accessed data
   - Solution: Proper indexing on date ranges and status fields