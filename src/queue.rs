use std::collections::{HashMap, VecDeque};
use std::time::{Duration, SystemTime};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct Message {
    pub id: String,
    pub body: String,
    pub receipt_handle: String,
    pub visibility_timeout: SystemTime,
}

pub struct Queue {
    pub name: String,
    pub url: String,
    messages: VecDeque<Message>,
    // Map of receipt_handle -> Message (for invisible messages)
    invisible_messages: HashMap<String, Message>,
    pub default_visibility_timeout: Duration,
}

impl Queue {
    pub fn new(name: String, url: String) -> Self {
        Queue {
            name,
            url,
            messages: VecDeque::new(),
            invisible_messages: HashMap::new(),
            default_visibility_timeout: Duration::from_secs(30),
        }
    }

    pub fn send_message(&mut self, body: String) -> Message {
        let id = Uuid::new_v4().to_string();
        let receipt_handle = Uuid::new_v4().to_string(); // Initial handle, changes on receive
        let message = Message {
            id,
            body,
            receipt_handle,
            visibility_timeout: SystemTime::UNIX_EPOCH, // Visible immediately
        };
        self.messages.push_back(message.clone());
        message
    }

    pub fn receive_messages(&mut self, max_messages: usize, visibility_timeout: Option<i32>) -> Vec<Message> {
        let mut result = Vec::new();
        let now = SystemTime::now();
        let timeout_duration = visibility_timeout
            .map(|s| Duration::from_secs(s as u64))
            .unwrap_or(self.default_visibility_timeout);

        // Check for messages that have become visible again from invisible_messages
        let mut visible_again = Vec::new();
        let mut handles_to_remove = Vec::new();
        
        for (handle, msg) in &self.invisible_messages {
             if msg.visibility_timeout < now {
                 visible_again.push(msg.clone());
                 handles_to_remove.push(handle.clone());
             }
        }
        
        for handle in handles_to_remove {
            self.invisible_messages.remove(&handle);
        }
        
        // Add them back to the front of the queue (SQS doesn't guarantee order, but this is reasonable)
        for msg in visible_again {
            self.messages.push_front(msg);
        }


        while result.len() < max_messages {
            if let Some(mut msg) = self.messages.pop_front() {
                // Update receipt handle and visibility timeout
                msg.receipt_handle = Uuid::new_v4().to_string();
                msg.visibility_timeout = now + timeout_duration;
                
                self.invisible_messages.insert(msg.receipt_handle.clone(), msg.clone());
                result.push(msg);
            } else {
                break;
            }
        }
        
        result
    }

    pub fn delete_message(&mut self, receipt_handle: &str) -> bool {
        if self.invisible_messages.remove(receipt_handle).is_some() {
            return true;
        }
        // Also check if it's in the main queue (shouldn't be if it was received, but for safety)
        // In a real SQS, you delete by receipt handle which is associated with a specific receive event.
        // Here we just check invisible messages because that's where "in-flight" messages live.
        false
    }
}
