import React, { FunctionComponent } from 'react';
import { Provider } from 'react-redux';

import { store } from '../../store/store';

const StoreProvider: FunctionComponent = ({ children }) => (
  <Provider store={store}>{children}</Provider>
);

export default StoreProvider;
