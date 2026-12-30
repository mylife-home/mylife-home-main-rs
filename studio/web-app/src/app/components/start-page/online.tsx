import { FunctionComponent } from 'react';

import { Container, Section, ItemLink } from './layout';
import { useAction } from '../lib/use-actions';
import {
  newOnlineComponentsViewTab,
  newOnlineHistoryTab,
  newOnlineInstancesViewTab,
  newOnlineLogsTab,
} from '../../store/tabs/slice';

const Online: FunctionComponent = () => {
  const newOnlineComponentsView = useAction(newOnlineComponentsViewTab);
  const newOnlineHistory = useAction(newOnlineHistoryTab);
  const newOnlineInstancesView = useAction(newOnlineInstancesViewTab);
  const newOnlineLogs = useAction(newOnlineLogsTab);

  return (
    <Container>
      <Section title="En ligne" />

      <ItemLink text="Logs" onClick={newOnlineLogs} />
      <ItemLink text="Historique" onClick={newOnlineHistory} />
      <ItemLink text="Vue des instances" onClick={newOnlineInstancesView} />
      <ItemLink text="Vue des composants" onClick={newOnlineComponentsView} />
    </Container>
  );
};

export default Online;
