use actix_web::{web, App, HttpServer, HttpResponse, Responder};
use actix_cors::Cors;
use serde_json::json;
use std::sync::Arc;
use dashmap::DashMap;
use tokio::sync::broadcast;
use uuid::Uuid;
use common::*;

struct TradingEngine {
    order_books: Arc<DashMap<String, Arc<OrderBook>>>,
}

impl TradingEngine {
    fn new() -> Self {
        Self {
            order_books: Arc::new(DashMap::new()),
        }
    }

    fn get_or_create_order_book(&self, symbol: &str) -> Arc<OrderBook> {
        if let Some(book) = self.order_books.get(symbol) {
            return book.clone();
        }
        
        let (tx, _) = broadcast::channel(1000);
        let book = Arc::new(OrderBook {
            symbol: symbol.to_string(),
            bids: DashMap::new(),
            asks: DashMap::new(),
            broadcast_tx: tx,
        });
        
        self.order_books.insert(symbol.to_string(), book.clone());
        book
    }

    fn process_order(&self, order: Order) -> Vec<Trade> {
        println!("Processing order: {:?} from user {:?}", order.id, order.user_id);
        // Simple matching logic
        let trades = Vec::new();
        
        // Broadcast update
        let order_book = self.get_or_create_order_book(&order.symbol);
        let snapshot = OrderBookSnapshot {
            symbol: order.symbol.clone(),
            bids: vec![],
            asks: vec![],
            timestamp: chrono::Utc::now().timestamp_millis(),
        };
        let _ = order_book.broadcast_tx.send(snapshot);
        
        trades
    }
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("🚀 Trading Engine starting on http://0.0.0.0:8080");
    
    let engine = web::Data::new(TradingEngine::new());
    
    HttpServer::new(move || {
        App::new()
            .wrap(Cors::permissive())
            .app_data(engine.clone())
            .route("/health", web::get().to(health_check))
            .route("/order", web::post().to(place_order))
            .route("/orderbook/{symbol}", web::get().to(get_order_book))
    })
    .bind(("0.0.0.0", 8080))?
    .run()
    .await
}

async fn health_check() -> impl Responder {
    HttpResponse::Ok().json(json!({"status": "healthy", "timestamp": chrono::Utc::now().timestamp()}))
}

async fn place_order(order: web::Json<Order>, engine: web::Data<TradingEngine>) -> impl Responder {
    let trades = engine.process_order(order.into_inner());
    HttpResponse::Ok().json(json!({"status": "success", "trades": trades}))
}

async fn get_order_book(symbol: web::Path<String>, engine: web::Data<TradingEngine>) -> impl Responder {
    let order_book = engine.get_or_create_order_book(&symbol);
    let snapshot = OrderBookSnapshot {
        symbol: symbol.to_string(),
        bids: vec![],
        asks: vec![],
        timestamp: chrono::Utc::now().timestamp_millis(),
    };
    HttpResponse::Ok().json(snapshot)
}
