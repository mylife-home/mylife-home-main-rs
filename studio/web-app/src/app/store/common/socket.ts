import type { ServiceRequest, ServerMessage, ServiceResponse, Notification } from '../../api/protocol';

const CALL_TIMEOUT = 60000;
const RECONNECT_DELAY = 1000;

export interface BeginRequestEvent {
  type: 'begin';
  id: string;
  service: string;
}

export interface EndRequestEvent {
  type: 'end';
  id: string;
}

export type RequestEvent = BeginRequestEvent | EndRequestEvent;

type Listener<T> = (value: T) => void;
type Unsubscribe = () => void;

class Listeners<T> {
  private readonly listeners = new Set<Listener<T>>();

  add(listener: Listener<T>): Unsubscribe {
    this.listeners.add(listener);
    return () => { this.listeners.delete(listener); };
  }

  emit(value: T) {
    for (const listener of this.listeners) {
      listener(value);
    }
  }
}

class ServerError extends Error {
  public readonly serverType: string;
  public readonly serverStack: string;

  constructor(serverError: { type: string; message: string; stack: string; }) {
    super(`An error occured server-side: ${serverError.message}`);
    this.serverType = serverError.type;
    this.serverStack = serverError.stack;
  }
}

interface PendingCall {
  service: string;
  timeout: ReturnType<typeof setTimeout>;
  resolve: (result: any) => void;
  reject: (error: Error) => void;
}

export class Socket {
  private readonly onlineListeners = new Listeners<boolean>();
  private readonly notificationListeners = new Listeners<Notification>();
  private readonly requestListeners = new Listeners<RequestEvent>();
  private readonly pendingCalls = new Map<string, PendingCall>();
  private webSocket: WebSocket | null = null;
  private online = false;
  private requestCounter = 0;

  /**
   * Open the connection, and keep reopening it whenever it is lost.
   */
  connect() {
    const webSocket = new WebSocket(makeWebSocketUrl('websocket'));
    this.webSocket = webSocket;

    webSocket.addEventListener('open', () => this.setOnline(true));
    webSocket.addEventListener('error', () => this.setOnline(false));
    webSocket.addEventListener('message', (event: MessageEvent) => this.handleMessage(event.data));

    webSocket.addEventListener('close', () => {
      this.setOnline(false);
      setTimeout(() => this.connect(), RECONNECT_DELAY);
    });
  }

  isOnline() {
    return this.online;
  }

  onOnlineChange(listener: Listener<boolean>) {
    return this.onlineListeners.add(listener);
  }

  onNotification(listener: Listener<Notification>) {
    return this.notificationListeners.add(listener);
  }

  onRequest(listener: Listener<RequestEvent>) {
    return this.requestListeners.add(listener);
  }

  async call<TResult = any>(service: string, payload: unknown): Promise<TResult> {
    const id = `${++this.requestCounter}`;

    this.requestListeners.emit({ type: 'begin', id, service });
    try {
      return await this.send(id, service, payload);
    } finally {
      this.requestListeners.emit({ type: 'end', id });
    }
  }

  private send(requestId: string, service: string, payload: any) {
    return new Promise<any>((resolve, reject) => {
      if (this.webSocket?.readyState !== WebSocket.OPEN) {
        throw new Error(`Cannot send request while disconnected: (service='${service}')`);
      }

      const request: ServiceRequest = { requestId, service, payload };
      this.webSocket.send(JSON.stringify(request));

      const timeout = setTimeout(() => {
        this.pendingCalls.delete(requestId);
        reject(new Error(`Request timeout after ${CALL_TIMEOUT / 1000} seconds: (service='${service}')`));
      }, CALL_TIMEOUT);

      this.pendingCalls.set(requestId, { service, timeout, resolve, reject });
    });
  }

  private setOnline(online: boolean) {
    if (this.online === online) {
      return;
    }

    this.online = online;

    if (!online) {
      this.rejectPendingCalls();
    }

    this.onlineListeners.emit(online);
  }

  private rejectPendingCalls() {
    const calls = Array.from(this.pendingCalls.values());
    this.pendingCalls.clear();

    for (const { service, timeout, reject } of calls) {
      clearTimeout(timeout);
      reject(new Error(`Disconnection while waiting response: (service='${service}')`));
    }
  }

  private handleMessage(data: unknown) {
    let message: ServerMessage;

    try {
      message = JSON.parse(data as string);
    } catch (error) {
      console.error('Failed to parse websocket message', error);
      return;
    }

    switch (message.type) {
      case 'notification':
        this.notificationListeners.emit(message as Notification);
        break;

      case 'service-response':
        this.handleResponse(message as ServiceResponse);
        break;
    }
  }

  private handleResponse({ requestId, error, result }: ServiceResponse) {
    const call = this.pendingCalls.get(requestId);
    if (!call) {
      return; // the call has already timed out
    }

    this.pendingCalls.delete(requestId);
    clearTimeout(call.timeout);

    if (error) {
      call.reject(new ServerError(error));
    } else {
      call.resolve(result);
    }
  }
}

function makeWebSocketUrl(path: string) {
  return new URL(path, document.baseURI).href.replace(/^http/, 'ws');
}

export const socket = new Socket();
