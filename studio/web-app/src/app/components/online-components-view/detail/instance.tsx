import { FunctionComponent, ReactNode } from 'react';
import { useSelector } from 'react-redux';

import { AppState } from '../../../store/types';
import { getInstance, getPlugin } from '../../../store/online-components-view/selectors';
import { PluginIcon } from '../../lib/icons';
import { LinkTarget } from '../common';
import { Title, Section, Fields, Info } from './layout';

interface InstanceProps {
  id: string;
  renderLink: (target: LinkTarget) => ReactNode;
}

const Instance: FunctionComponent<InstanceProps> = ({ id, renderLink }) => {
  const instance = useSelector((state: AppState) => getInstance(state, id));

  return (
    <>
      <Title type="instance" title={instance.display} />

      <Fields>
        <Info name="Composants" value={`${instance.components.length}`} />
      </Fields>

      <Section icon={PluginIcon} title={`Plugins (${instance.plugins.length})`} count={instance.plugins.length}>
        {instance.plugins.map(pluginId => <PluginItem key={pluginId} id={pluginId} renderLink={renderLink} />)}
      </Section>
    </>
  );
};

export default Instance;

const PluginItem: FunctionComponent<InstanceProps> = ({ id, renderLink }) => {
  const plugin = useSelector((state: AppState) => getPlugin(state, id));
  const count = plugin.components.length;

  return (
    <>
      <span>{renderLink({ type: 'plugin', id, display: plugin.display })}</span>
      <span className="secondary wide">{count} {count > 1 ? 'composants' : 'composant'}</span>
    </>
  );
};
