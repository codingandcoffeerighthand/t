#!/bin/bash

# Quick Start Script for Chat Application
# This script helps you get started quickly

set -e

echo "🚀 Chat Application - Quick Start"
echo "=================================="
echo

# Check if Docker is running
if ! docker info > /dev/null 2>&1; then
    echo "❌ Docker is not running. Please start Docker first."
    exit 1
fi

echo "✅ Docker is running"
echo

# Start infrastructure
echo "📦 Starting PostgreSQL and Jaeger..."
docker-compose up -d

echo "⏳ Waiting for services to be ready..."
sleep 5

# Check if PostgreSQL is ready
until docker-compose exec -T postgres pg_isready -U postgres > /dev/null 2>&1; do
    echo "   Waiting for PostgreSQL..."
    sleep 2
done

echo "✅ PostgreSQL is ready"
echo "✅ Jaeger is ready"
echo

# Build the application
echo "🔨 Building the application..."
cargo build

echo
echo "✅ Build complete!"
echo

# Run the application
echo "🎬 Starting the chat application..."
echo
echo "Server will start at: http://localhost:8080"
echo "Jaeger UI: http://localhost:16686"
echo
echo "Press Ctrl+C to stop the server"
echo
echo "=================================="
echo

cargo run
