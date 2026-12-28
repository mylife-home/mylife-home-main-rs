import { AppStore } from '../types';
import { socket } from '../common/socket';
import { online, beginRequest, endRequest } from './actions';

export default function connectSocketStatus({ dispatch }: AppStore) {
  socket.onOnlineChange(value => dispatch(online(value)));

  socket.onRequest(event => {
    switch (event.type) {
      case 'begin':
        dispatch(beginRequest({ id: event.id, service: event.service }));
        break;

      case 'end':
        dispatch(endRequest(event.id));
        break;
    }
  });
}
