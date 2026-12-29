import React, { FunctionComponent, PropsWithChildren } from 'react';
import { Provider } from 'react-redux';

import { store } from '../../store/store';

const StoreProvider: FunctionComponent<PropsWithChildren> = ({ children }) => (
  <Provider store={store}>{children}</Provider>
);

export default StoreProvider;
