# Crucible Architecture

## Overview

Crucible is a modern Manufacturing Execution System (MES) built with a monorepo structure combining Rust backend and React frontend.

## System Components

### Backend (Rust)
- **Web Framework**: Actix Web
- **Database**: SQLx with support for PostgreSQL and SQLite
- **Data Processing**: Async/await with Tokio runtime
- **Serialization**: Serde for JSON handling
- **AI/ML Integration**: Tch-rs for PyTorch bindings
- **Configuration**: Config crate for environment management

### Frontend (React)
- **Framework**: React with TypeScript
- **Routing**: React Router
- **UI Library**: Material UI (MUI)
- **Data Visualization**: Recharts
- **HTTP Client**: Axios
- **State Management**: React hooks and context

## Data Flow

1. Manufacturing equipment sends data to backend
2. Backend processes and stores data in database
3. Frontend fetches data via REST API
4. Frontend displays real-time dashboards and analytics
5. AI models provide predictive insights

## API Design

### Production Endpoints
- `GET /api/production` - Get current production status
- `GET /api/production/history` - Get production history
- `POST /api/production` - Create new production record

### Quality Endpoints
- `GET /api/quality` - Get current quality metrics
- `GET /api/quality/history` - Get quality history
- `POST /api/quality` - Create quality report

### Maintenance Endpoints
- `GET /api/maintenance` - Get maintenance schedule
- `GET /api/maintenance/history` - Get maintenance history
- `POST /api/maintenance` - Create maintenance task

## AI Integration Points

1. **Predictive Maintenance**: Analyze equipment data to predict failures
2. **Quality Control**: Detect anomalies in production processes
3. **Production Optimization**: Optimize scheduling and resource allocation
4. **Demand Forecasting**: Predict future production needs