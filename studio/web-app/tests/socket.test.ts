import assert from 'node:assert/strict';
import { beforeEach, mock, test } from 'node:test';
import { Socket } from '../src/app/store/common/socket.ts';

class FakeWebSocket extends EventTarget {
  static readonly OPEN = 1;
  static instances: FakeWebSocket[] = [];

  readonly url: string;
  readyState = 0;
  sent: any[] = [];

  constructor(url: string) {
    super();
    this.url = url;
    FakeWebSocket.instances.push(this);
  }

  send(data: string) {
    this.sent.push(JSON.parse(data));
  }

  open() {
    this.readyState = 1;
    this.dispatchEvent(new Event('open'));
  }

  close() {
    this.readyState = 3;
    this.dispatchEvent(new Event('close'));
  }

  receive(message: unknown) {
    this.receiveRaw(JSON.stringify(message));
  }

  receiveRaw(data: string) {
    this.dispatchEvent(new MessageEvent('message', { data }));
  }
}

Object.assign(globalThis, { WebSocket: FakeWebSocket, document: { baseURI: 'http://studio:8002/' } });

let socket: Socket;

beforeEach(() => {
  mock.timers.reset();
  mock.timers.enable({ apis: ['setTimeout'] });
  FakeWebSocket.instances = [];
  socket = new Socket();
  socket.connect();
});

const current = () => FakeWebSocket.instances.at(-1)!;

test('connects next to the page', () => {
  assert.equal(current().url, 'ws://studio:8002/websocket');
});

test('resolves each call with its own response', async () => {
  current().open();
  const first = socket.call('service', { a: 1 });
  const second = socket.call('service', { a: 2 });
  const [request1, request2] = current().sent;
  assert.deepEqual(request1, { requestId: request1.requestId, service: 'service', payload: { a: 1 } });

  current().receive({ type: 'service-response', requestId: request2.requestId, result: 'second', error: null });
  current().receive({ type: 'service-response', requestId: request1.requestId, result: 'first', error: null });
  assert.deepEqual(await Promise.all([first, second]), ['first', 'second']);
});

test('sends calls in the order they are made', () => {
  current().open();
  socket.call('first', null).catch(() => {});
  socket.call('second', null).catch(() => {});
  assert.deepEqual(current().sent.map(request => request.service), ['first', 'second']);
});

test('rejects a call the server fails', async () => {
  current().open();
  const promise = socket.call('service', null);
  const [{ requestId }] = current().sent;
  current().receive({ type: 'service-response', requestId, result: null, error: { type: 'type', message: 'boom', stack: 'stack' } });
  await assert.rejects(promise, { message: 'An error occured server-side: boom', serverType: 'type', serverStack: 'stack' });
});

test('rejects a call made while disconnected', async () => {
  await assert.rejects(socket.call('service', null), /Cannot send request while disconnected/);
});

test('rejects the pending calls on disconnection', async () => {
  current().open();
  const promise = socket.call('service', null);
  current().close();
  await assert.rejects(promise, /Disconnection while waiting response/);
});

test('rejects a call left without response, and ignores a late one', async () => {
  current().open();
  const promise = socket.call('service', null);
  mock.timers.tick(60000);
  await assert.rejects(promise, /Request timeout after 60 seconds/);
  current().receive({ type: 'service-response', requestId: current().sent[0].requestId, result: null, error: null });
});

test('reports the begin and end of each call, failed or not', async () => {
  const events: string[] = [];
  socket.onRequest(event => events.push(event.type));
  await assert.rejects(socket.call('service', null));
  assert.deepEqual(events, ['begin', 'end']);
});

test('reports online changes once, and reconnects', () => {
  const changes: boolean[] = [];
  socket.onOnlineChange(online => changes.push(online));

  current().open();
  current().dispatchEvent(new Event('error'));
  current().close();
  assert.equal(FakeWebSocket.instances.length, 1);

  mock.timers.tick(1000);
  assert.equal(FakeWebSocket.instances.length, 2);
  current().open();
  assert.deepEqual(changes, [true, false, true]);
});

test('delivers notifications until unsubscribed, and survives invalid messages', () => {
  const error = mock.method(console, 'error', () => {});
  const received: unknown[] = [];
  const unsubscribe = socket.onNotification(notification => received.push(notification.data));

  current().receiveRaw('not json');
  current().receive({ type: 'notification', notifierType: 'type', notifierId: '1', data: 'a' });
  unsubscribe();
  current().receive({ type: 'notification', notifierType: 'type', notifierId: '1', data: 'b' });

  assert.deepEqual(received, ['a']);
  assert.equal(error.mock.callCount(), 1);
  error.mock.restore();
});
