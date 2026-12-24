/**
 * Lends things from their list.
 *
 * @module local_loans/items
 */
import Ajax from 'core/ajax';
import Notification from 'core/notification';
import {getString} from 'core/str';

/**
 * Starts listening to the list.
 */
export const init = () => {
    document.addEventListener('click', async(event) => {
        if (!event.target.closest('[data-action="lend"]')) {
            return;
        }
        const [answer] = Ajax.call([{methodname: 'local_loans_lend', args: {itemid: 1, userid: 2}}]);
        await answer;
        Notification.addNotification({message: await getString('code', 'local_loans')});
    });
};
