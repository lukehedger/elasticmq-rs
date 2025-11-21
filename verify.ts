const BASE_URL = "http://localhost:9324";

async function makeRequest(url: string, data: Record<string, string>) {
    const params = new URLSearchParams(data);
    try {
        const response = await fetch(url, {
            method: "POST",
            body: params,
            headers: {
                "Content-Type": "application/x-www-form-urlencoded",
            },
        });
        const text = await response.text();
        return { status: response.status, text };
    } catch (error) {
        console.error("Request failed:", error);
        return { status: 500, text: String(error) };
    }
}

async function testCreateQueue(queueName: string) {
    console.log(`Creating queue: ${queueName}`);
    const data = {
        "Action": "CreateQueue",
        "QueueName": queueName
    };
    const { status, text } = await makeRequest(BASE_URL, data);
    console.log(`Status: ${status}`);
    console.log(`Response: ${text}`);
    return status === 200;
}

async function testSendMessage(queueUrl: string, body: string) {
    console.log(`Sending message to ${queueUrl}`);
    const data = {
        "Action": "SendMessage",
        "QueueUrl": queueUrl,
        "MessageBody": body
    };
    const { status, text } = await makeRequest(BASE_URL, data);
    console.log(`Status: ${status}`);
    console.log(`Response: ${text}`);
    return status === 200;
}

async function testReceiveMessage(queueUrl: string) {
    console.log(`Receiving message from ${queueUrl}`);
    const data = {
        "Action": "ReceiveMessage",
        "QueueUrl": queueUrl,
        "MaxNumberOfMessages": "1",
        "VisibilityTimeout": "10"
    };
    const { status, text } = await makeRequest(BASE_URL, data);
    console.log(`Status: ${status}`);
    console.log(`Response: ${text}`);
    return text;
}

async function testDeleteMessage(queueUrl: string, receiptHandle: string) {
    console.log(`Deleting message from ${queueUrl} with handle ${receiptHandle}`);
    const data = {
        "Action": "DeleteMessage",
        "QueueUrl": queueUrl,
        "ReceiptHandle": receiptHandle
    };
    const { status, text } = await makeRequest(BASE_URL, data);
    console.log(`Status: ${status}`);
    console.log(`Response: ${text}`);
    return status === 200;
}

async function main() {
    const queueName = "test-queue-ts";
    const queueUrl = `${BASE_URL}/queue/${queueName}`;

    if (!await testCreateQueue(queueName)) {
        console.log("Failed to create queue");
        return;
    }

    const messageBody = "Hello, ElasticMQ Rust from TypeScript!";
    if (!await testSendMessage(queueUrl, messageBody)) {
        console.log("Failed to send message");
        return;
    }

    const receiveResponse = await testReceiveMessage(queueUrl);

    const match = receiveResponse.match(/<ReceiptHandle>(.*?)<\/ReceiptHandle>/);
    if (match) {
        const receiptHandle = match[1];
        console.log(`Got receipt handle: ${receiptHandle}`);

        if (!await testDeleteMessage(queueUrl, receiptHandle)) {
            console.log("Failed to delete message");
            return;
        }

        console.log("Verification Successful!");
    } else {
        console.log("Failed to extract receipt handle");
    }
}

// Wait a bit for server if needed, though usually it's already running
setTimeout(main, 1000);
